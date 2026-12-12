//! O registro real cumpre o contrato de assets usado pelos fakes (#19/#21).

use api::AssetLoader;
use assets::Registry;

#[test]
fn registry_is_stable_for_missing_names_through_the_trait() {
    let mut registry = Registry::new();
    let (first, label) = AssetLoader::resolve_or_placeholder(&mut registry, "hero");
    assert_eq!(label.as_deref(), Some("hero"));
    assert!(AssetLoader::sprite(&registry, first).is_some());
    assert_eq!(AssetLoader::resolve(&registry, "hero"), None);
    assert_eq!(AssetLoader::sprites(&registry).len(), 1);

    let (again, label) = AssetLoader::resolve_or_placeholder(&mut registry, "hero");
    assert_eq!(first, again);
    assert_eq!(label.as_deref(), Some("hero"));
    assert_eq!(AssetLoader::sprites(&registry).len(), 1);
}
