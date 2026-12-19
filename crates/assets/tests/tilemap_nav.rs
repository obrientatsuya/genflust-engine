//! Tilemap roundtrip, optional solid collision data and bounded A* (ENG-06-06/07).
use assets::{NavGrid, TileMap, load_tilemap, render_tilemap, validate_tilemap};

#[test]
fn tilemap_roundtrip_preserves_solid_and_autotile_data() {
    let text = r#"schema = 1
tileset = "tiles"
width = 4
height = 2
tiles = [1, 2, 0, 1, 0, 1, 2, 0]
solid = [2]

[[autotile]]
name = "grass"
base = 1

[[autotile.rules]]
neighbors = ["north"]
tile = 2
"#;
    let map: TileMap = toml::from_str(text).unwrap();
    validate_tilemap(&map).unwrap();
    let rendered = render_tilemap(&map).unwrap();
    let again: TileMap = toml::from_str(&rendered).unwrap();
    assert_eq!(map, again);
    assert!(again.is_solid(1, 0));
    assert!(!again.is_solid(0, 0));
    assert!(!again.is_solid(9, 0));
    assert!(map.solid == vec![2] && map.autotile.len() == 1);
}

#[test]
fn nav_grid_paths_are_deterministic_bounded_and_react_to_obstacles() {
    let map = TileMap {
        schema: 1,
        tileset: "tiles".into(),
        width: 4,
        height: 2,
        tiles: vec![1, 2, 1, 1, 0, 0, 0, 0],
        solid: vec![2],
        autotile: Vec::new(),
    };
    validate_tilemap(&map).unwrap();
    assert!(map.is_solid(1, 0));
    let grid = NavGrid::from_map(&map);
    let path = grid.find_path((0, 0), (3, 0), 100).unwrap();
    assert_eq!(path.len(), 6);
    assert_eq!(path.first(), Some(&(0, 0)));
    assert_eq!(path.last(), Some(&(3, 0)));
    assert!(!path.contains(&(1, 0)));
    assert_eq!(path, grid.find_path((0, 0), (3, 0), 100).unwrap());
    let batch = grid
        .find_paths(&[((0, 0), (2, 0)), ((0, 0), (3, 1))], 100)
        .unwrap();
    assert_eq!(batch.len(), 2);
    assert_eq!((batch[0].len(), batch[1].len()), (5, 5));
    assert_eq!(
        grid.find_path((1, 0), (3, 0), 100).unwrap_err().code,
        "E173"
    );
    assert_eq!(
        grid.find_path((0, 0), (9, 0), 100).unwrap_err().code,
        "E173"
    );
    assert_eq!(grid.find_path((0, 0), (3, 0), 2).unwrap_err().code, "E173");
    assert!(
        grid.find_path((0, 0), (3, 1), 100)
            .unwrap()
            .contains(&(3, 1))
    );

    // Opening the obstacle updates the grid and shortens the route.
    let mut open = map.clone();
    open.solid.clear();
    let grid2 = NavGrid::from_map(&open);
    assert_eq!(grid2.find_path((0, 0), (3, 0), 100).unwrap().len(), 4);
}

#[test]
fn load_tilemap_rejects_invalid_solid_lists_with_e153() {
    let dir = std::env::temp_dir().join(format!("genflust-tilemap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bad.toml");
    std::fs::write(
        &path,
        "schema = 1\ntileset = \"tiles\"\nwidth = 2\nheight = 1\ntiles = [1, 2]\nsolid = [0]\n",
    )
    .unwrap();
    assert_eq!(load_tilemap(&path).unwrap_err().code, "E153");
    std::fs::write(
        &path,
        "schema = 1\ntileset = \"tiles\"\nwidth = 2\nheight = 1\ntiles = [1, 2]\nsolid = [2, 2]\n",
    )
    .unwrap();
    assert_eq!(load_tilemap(&path).unwrap_err().code, "E153");
    let _ = std::fs::remove_dir_all(&dir);
}
