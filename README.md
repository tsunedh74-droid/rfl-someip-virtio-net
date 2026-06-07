# rfl-someip-virtio-net

A proof-of-concept **Rust-for-Linux (RFL) kernel module** that intercepts and validates SOME/IP UDP packets at the netfilter layer before they reach user space, combined with a QEMU `virtio-net` test environment and a throughput benchmark suite.

> **Status:** Sandbox / proof-of-concept. Not production-ready. The netfilter hook registration uses a stub pending full RFL `kernel::net::netfilter` API stabilization.

---

## What Problem Does This Solve

In automotive SDV stacks (e.g., AUTOSAR AP, vsomeip), SOME/IP traffic arrives over a virtual network (e.g., `virtio-net` between QEMU guests). Malformed packets — wrong protocol version, truncated headers, bad length fields — are normally caught only in user-space daemons (vsomeip, CommonAPI), wasting CPU cycles on full socket receive, copy-to-user, and application-layer parsing.

This module pushes a lightweight validity check into the kernel via a **netfilter hook**: malformed SOME/IP packets are dropped in-kernel before any copy-to-user occurs. The benchmark suite measures the throughput delta between the fast-path (kernel drop) and the baseline (user-space receive).

---

## Repository Layout

```
rfl-someip-virtio-net/
├── rfl_someip_fastpath/        # Rust-for-Linux kernel module
│   ├── Kbuild                  # Kbuild file — links lib + parser + hook
│   └── src/
│       ├── lib.rs              # Module entry point, init/drop
│       ├── someip_parser.rs    # Zero-allocation 16-byte SOME/IP header parser
│       └── netfilter_hook.rs   # Netfilter hook registration and per-packet verdict
│
├── qemu_network_setup/
│   └── setup_tap_bridge.sh     # Creates tap/bridge network for two QEMU guests
│
├── benchmark_suite/
│   └── someip_flood_test.c     # Sends 100k SOME/IP UDP packets, reports pkt/s
│
└── user_space_daemon/
    └── dummy_someip_receiver.rs # Bare UDP receiver for baseline benchmark comparison
```

---

## Architecture

```
 QEMU Guest A                    QEMU Guest B
 (sender)                        (receiver)
    |                                |
 virtio-net                      virtio-net
    |                                |
    +--------- tap0 -- br-someip -- tap1 -----+
                         |
               [Linux Host Kernel]
                         |
             rfl_someip_fastpath.ko
             (netfilter NF_INET_PRE_ROUTING)
                         |
              ACCEPT valid SOME/IP  /  DROP malformed
                         |
               user_space_daemon (port 30490)
```

The netfilter hook intercepts every UDP packet on port `30490`. The `someip_parser` checks:
1. Minimum header size (16 bytes)
2. Protocol version == `0x01`
3. `length` field consistency against actual payload size

Packets failing any check are dropped in-kernel. Valid packets pass through to the user-space receiver.

---

## Components

### `rfl_someip_fastpath` — Kernel Module (Rust)

| File | Responsibility |
|---|---|
| `lib.rs` | `module!` macro entry point; calls `netfilter_hook::register()` on load, `unregister()` on drop |
| `someip_parser.rs` | Zero-copy `#[repr(C, packed)]` struct over a `&[u8]` slice; validates proto version and length field |
| `netfilter_hook.rs` | Hook registration stub + `verdict()` function — accepts or drops per packet |

**SOME/IP header fields parsed:**

| Offset | Field | Validation |
|---|---|---|
| 0–1 | Service ID | — |
| 2–3 | Method ID | — |
| 4–7 | Length | Must be consistent with payload size |
| 8–9 | Client ID | — |
| 10–11 | Session ID | — |
| 12 | Protocol Version | Must be `0x01` |
| 13 | Interface Version | — |
| 14 | Message Type | — |
| 15 | Return Code | — |

### `qemu_network_setup/setup_tap_bridge.sh`

Creates a Linux bridge `br-someip` with two TAP interfaces (`tap0`, `tap1`) and assigns the host-side IP `192.168.100.1/24`. Run this on the host before starting QEMU guests.

### `benchmark_suite/someip_flood_test.c`

Sends 100,000 minimal SOME/IP Request packets to `192.168.100.2:30490` over UDP and reports packets-per-second. Intended to be run on Guest A while the kernel module is loaded on the host.

### `user_space_daemon/dummy_someip_receiver.rs`

Binds to `:30490` and counts incoming packets. Used as the baseline — run this without the kernel module loaded to measure unfiltered user-space receive throughput.

---

## Build Requirements

| Component | Requirement |
|---|---|
| Kernel module | Linux kernel with Rust-for-Linux support (≥ 6.1), `rustc` nightly, `rust-analyzer` optional |
| Benchmark | GCC or Clang, standard C library |
| User-space daemon | Rust stable toolchain (`cargo build`) |
| Network setup | `iproute2`, `sudo` / root access |

### Build the Kernel Module

```bash
# From the kernel source tree root, with RFL configured:
make LLVM=1 M=<path-to>/rfl_someip_fastpath modules

# Load:
sudo insmod rfl_someip_fastpath.ko

# Verify:
dmesg | grep someip_fastpath
# Expected: someip_fastpath: netfilter hook registered
#           someip_fastpath: hook on UDP port 30490

# Unload:
sudo rmmod someip_fastpath
```

> Kernel config required: `CONFIG_RUST=y`, `CONFIG_SOMEIP_FASTPATH=m` (add to your defconfig).

### Set Up QEMU Network

```bash
cd qemu_network_setup
chmod +x setup_tap_bridge.sh
./setup_tap_bridge.sh
# Output: [OK] Bridge br-someip ready with tap0, tap1
```

Start two QEMU guests with `-netdev tap,id=net0,ifname=tap0` and `tap1` respectively. Assign Guest A `192.168.100.2/24` and Guest B `192.168.100.3/24`.

### Build and Run the Benchmark

```bash
# On Guest A (sender):
gcc -O2 -o someip_flood benchmark_suite/someip_flood_test.c
./someip_flood
# Output: Sent 100000 pkts in 0.312s = 320512 pkt/s

# On Guest B (receiver — baseline, module NOT loaded):
cd user_space_daemon
cargo build --release
./target/release/dummy_someip_receiver
```

---

## Benchmark Interpretation

Run two passes:

1. **Baseline** — module unloaded, dummy receiver on Guest B. Measure pkt/s at receiver.
2. **Fast-path** — module loaded on host. Send malformed packets (set `proto_ver = 0x00` in the test). Receiver count should stay flat; sender pkt/s reflects kernel drop throughput.

The delta between baseline receive rate and fast-path drop rate quantifies the per-packet cost saved by the kernel filter.

---

## Known Limitations and TODOs

- Netfilter hook registration is a **stub** — `kernel::net::netfilter::NfHook` is not yet stable in RFL. The `register()`/`unregister()` functions print a log message but do not wire into the actual netfilter subsystem. Full integration requires tracking RFL netfilter bindings progress.
- `#[repr(C, packed)]` parsing uses an `unsafe` pointer cast. This is sound given the size check, but a safe byte-level parser (e.g., using `zerocopy`) would be preferable once that crate has RFL support.
- No SD (Service Discovery) packet handling — only unicast Request/Response/Notification message types are in scope.
- The benchmark target IP (`192.168.100.2`) is hardcoded. Parameterize via CLI argument for general use.
- No Kconfig entry exists yet — `CONFIG_SOMEIP_FASTPATH` must be added to the kernel Kconfig manually.

---

## Relation to Upstream Work

This project is a sandbox companion to upstream Linux kernel work in the PCIe endpoint and networking subsystems. The SOME/IP parser design follows the same zero-allocation, `repr(C)` pattern used in production kernel drivers. The RFL module structure mirrors the patterns in `samples/rust/` in the upstream kernel tree.

---

## License

`SPDX-License-Identifier: GPL-2.0`

All kernel module source files are GPL-2.0. The benchmark (`someip_flood_test.c`) and user-space daemon are also GPL-2.0 for consistency. See individual file headers.

---

## Author

**Sumedh** — [`@tsunedh74-droid`](https://github.com/tsunedh74-droid)

Embedded Linux platform software engineer. Interests: Linux kernel networking, Rust-for-Linux, automotive SDV (SOME/IP, virtio), PCIe endpoint drivers.
