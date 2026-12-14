use cr_cli::{violations, workspace_edges};

fn edge(a: &str, b: &str) -> (String, String) {
    (a.to_string(), b.to_string())
}

#[test]
fn layer_rules_reject_forbidden_edges() {
    assert_eq!(violations(&[edge("cr-domain", "cr-app")]).len(), 1);
    assert_eq!(violations(&[edge("cr-app", "cr-mdl")]).len(), 1);
    assert_eq!(violations(&[edge("cr-mdl", "cr-export")]).len(), 1);
    assert!(violations(&[edge("cr-mdl", "cr-app"), edge("cr-cli", "cr-mdl")]).is_empty());
}

#[test]
fn workspace_respects_layer_rules() {
    assert_eq!(
        violations(&workspace_edges()),
        Vec::<(String, String)>::new()
    );
}
