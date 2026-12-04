kind: **BREAKING**: `configurant` feature moves to ConfigurAnt 0.8.11
---
- **Breaking** (feature `configurant`): the dependency moves from ConfigurAnt 0.7.2 to 0.8.11. `project_settings` and `secret_sources`
  take ConfigurAnt types, so an application must use the same release line.
- Added `webhostant::configurant_source::CONFIGURANT_FRAGMENT`, a schema fragment naming WebHostAnt's own options (health path, wait
  deadline and interval, Cloudflare project folder, Render workspace, image and plan). An application mounts it and reads the values;
  WebHostAnt does not read them by itself. A test mounts it and compares the health path and wait defaults and the plan list with the code.
- Patch offered by the ConfigurAnt lane.
