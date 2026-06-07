#!/bin/bash
# Set up tap/bridge network for virtio-net QEMU guests
set -euo pipefail
BR=br-someip; TAP0=tap0; TAP1=tap1
sudo ip link add $BR type bridge
for tap in $TAP0 $TAP1; do
    sudo ip tuntap add dev $tap mode tap
    sudo ip link set $tap master $BR
    sudo ip link set up $tap
done
sudo ip addr add 192.168.100.1/24 dev $BR
sudo ip link set up $BR
echo "[OK] Bridge $BR ready with $TAP0, $TAP1"
