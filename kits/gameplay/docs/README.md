# gameplay kit (ENG-06-14)

Optional gameplay components kept outside the core as small Luau controllers.
Copy `controllers/*.luau` into the project `controllers/` and enable the plugin
(`engine plugin add gameplay` after copying `kits/gameplay` to `plugins/gameplay`)
or copy the controller files directly; the plugin entry only marks
`scene.set("kit_gameplay", "ready")`.

- `inventory.luau`: `collect` / `drop` messages move item entities through
  `ent.attach` / `ent.detach` and keep scalar `items`, `owner`, `held` props.
- `equipment.luau`: `equip` / `unequip` messages reuse a single equipped item,
  emit `equipped`, and store `equipped` / `bonus` scalars (identity preserved).
- `camera.luau`: camera entity follows a `follow` target with a clamped factor;
  a camera entity has its own transform and never changes target components.
- `dialog.luau`: scalar state machine (`dialog_open`, `page`, `pages`) emitting
  `dialog_changed` / `dialog_closed`; presentation/UI stays in the project.

Limits: one controller per entity remains the core contract; props are scalar
(no nested inventory lists; use item entities and logical/spatial relations);
no UI layout, localization or network sync is provided by this kit.