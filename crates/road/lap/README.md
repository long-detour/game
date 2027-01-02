# The lap's line and land

- `line.csv`: the middle of a real race track and its width to both sides, every five metres, unchanged from
  [TUMFTM/racetrack-database](https://github.com/TUMFTM/racetrack-database). Made by the Chair of Automotive
  Technology of the Technical University of Munich from OpenStreetMap and satellite pictures. LGPL-3.0, which
  is in `LICENSE`. It covers this file, and not the rest of the game.
- `land.txt`: how high the land is there, every 60 m, from EU-DEM (Copernicus programme, European Union),
  read by `tools/lap-heights.py` through opentopodata.org.

`../src/lap.rs` makes the lap from both.
