use provider::registry::{HostVersions, PluginInstallation, PluginManifest, target_violations};
use semver::Version;
use std::collections::BTreeMap;

#[test]
fn validate_a_target_before_replacing_the_current_installation() {
    let parse = |text| PluginInstallation::<String> {
        manifest: yaml_serde::from_str::<PluginManifest>(text).unwrap(),
        capabilities: Default::default(),
        bindings: Default::default(),
    };
    let mut billing = parse(
        "name: billing\nkind: billing\nversion: 3.2.0\ncompatibility: {core: '^4'}\nrequires: [{installation: payments, kind: payment, version: '^5', contract: '^1'}]",
    );
    billing.bindings.insert("payments".into(), "stripe".into());
    let payment = parse("name: stripe\nkind: payment\nversion: 5.1.0\ncontracts: {payment: 1.0.0}");
    let mut graph = BTreeMap::from([("billing".into(), billing), ("stripe".into(), payment)]);
    let host = HostVersions::new(Version::new(4, 1, 0));
    assert!(target_violations(&graph, &host).is_empty());
    assert!(!target_violations(&graph, &HostVersions::new(Version::new(5, 0, 0))).is_empty());
    graph.remove("stripe");
    assert!(!target_violations(&graph, &host).is_empty());
}
