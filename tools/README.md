# Where the pictures in `game/assets` come from

They're made from Poly Haven's scans (CC0) with these scripts. Only needed to change them. In an empty folder `refs/dl`:

```sh
python3 tools/getgltf.py get jacaranda_tree tree_small_02 pine_tree_01 searsia_lucida wild_rooibos_bush grass_medium_01 grass_medium_02
python3 tools/gettex.py 2k asphalt_pit_lane asphalt_02 withered_grass grass_path_2 rock_face_03 leafy_grass
```

- `plant.py oak OUT` and so on: cuts a scanned tree of up to 7 million triangles down to about 2,000. The trunk is simplified; the leaves become crossed cards with photographs of the same tree's own twigs. It also photographs the whole tree from four sides, for far away.
- `grass.py OUT`: tufts from scanned blades, dried.
- `ground.py`: evens out brightness so that repeats don't show, and packs height and roughness.
- `sky.py SKY.hdr OUT`: raises the sun to 9 degrees, turns it to where the game has it, and works out the light the sky gives.

They need Python with numpy, scipy, opencv-python-headless, pillow and fast-simplification.
