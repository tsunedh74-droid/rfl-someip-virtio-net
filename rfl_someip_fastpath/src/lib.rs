// SPDX-License-Identifier: GPL-2.0
//! RFL SOME/IP fast-path kernel module — registers netfilter hook.
use kernel::prelude::*;
mod someip_parser;
mod netfilter_hook;

module! {
    type: SomeipFastpath,
    name: "someip_fastpath",
    author: "SDV Sandbox",
    description: "Rust-for-Linux SOME/IP kernel fast-path filter",
    license: "GPL",
}
struct SomeipFastpath;
impl kernel::Module for SomeipFastpath {
    fn init(_: &'static ThisModule) -> Result<Self> {
        netfilter_hook::register()?;
        pr_info!("someip_fastpath: netfilter hook registered\n");
        Ok(Self)
    }
}
impl Drop for SomeipFastpath {
    fn drop(&mut self) { netfilter_hook::unregister(); }
}
