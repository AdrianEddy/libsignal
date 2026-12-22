//
// Copyright 2026 Signal Messenger, LLC.
// SPDX-License-Identifier: AGPL-3.0-only
//

//! [`DnsResolver::new_custom`] in a build without the `test-util` feature: an
//! integration test links the library as a dependent does. `test-util` is off in
//! a run of this crate alone with its default features (`cargo test -p
//! libsignal-net-infra`). `--all-features` turns it on, and so does a
//! `--workspace` run, through the dev-dependencies of libsignal-net and
//! libsignal-net-chat; the test then checks only the lookup.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use libsignal_net_infra::dns::dns_lookup::{DnsLookup, DnsLookupRequest};
use libsignal_net_infra::dns::lookup_result::LookupResult;
use libsignal_net_infra::dns::{self, DnsResolver};

const ADDRESS: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

/// Answers every name with [`ADDRESS`], keeping the names it was asked.
#[derive(Debug)]
struct Answering {
    asked: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl DnsLookup for Answering {
    async fn dns_lookup(&self, request: DnsLookupRequest) -> dns::Result<LookupResult> {
        self.asked
            .lock()
            .expect("not poisoned")
            .push(request.hostname.to_string());
        Ok(LookupResult::new(vec![ADDRESS], vec![]))
    }
}

#[tokio::test]
async fn new_custom_without_test_util() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let resolver = DnsResolver::new_custom(vec![(
        Box::new(Answering {
            asked: Arc::clone(&asked),
        }),
        Duration::from_secs(5),
    )]);

    let result = resolver
        .lookup_ip("chat.example.org")
        .await
        .expect("the lookup answers");

    assert_eq!(result.iter().collect::<Vec<_>>(), [IpAddr::V4(ADDRESS)]);
    assert_eq!(*asked.lock().expect("not poisoned"), ["chat.example.org"]);
}
