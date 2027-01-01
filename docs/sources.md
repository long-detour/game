# Where the pictures come from

The code is under the MIT licence. Everything here is public domain (CC0), except your car and the birches: see below. There are no recordings: every sound is worked out from numbers.

From Poly Haven (CC0), reworked with the scripts in `tools/` into `game/assets/`:

- Sky, and the light it gives: [Rocky Ridge (Pure Sky)](https://polyhaven.com/a/rocky_ridge_puresky).
- Road and land: [Asphalt Pit Lane](https://polyhaven.com/a/asphalt_pit_lane), [Asphalt 02](https://polyhaven.com/a/asphalt_02), [Withered Grass](https://polyhaven.com/a/withered_grass), [Grass Path 2](https://polyhaven.com/a/grass_path_2), [Rock Face 03](https://polyhaven.com/a/rock_face_03), [Forrest Ground 01](https://polyhaven.com/a/forrest_ground_01). Trunks: [Pine Bark](https://polyhaven.com/a/pine_bark).
- What people have built: [Rough Wood](https://polyhaven.com/a/rough_wood), [Rock Wall 10](https://polyhaven.com/a/rock_wall_10), [Rusty Metal 02](https://polyhaven.com/a/rusty_metal_02), [Rusty Metal Sheet](https://polyhaven.com/a/rusty_metal_sheet), [Barrel 03](https://polyhaven.com/a/barrel_03), [Old Tyre](https://polyhaven.com/a/old_tyre).
- Plants: [Pine Tree 01](https://polyhaven.com/a/pine_tree_01), [Searsia Lucida](https://polyhaven.com/a/searsia_lucida), [Wild Rooibos Bush](https://polyhaven.com/a/wild_rooibos_bush), [Grass Medium 01](https://polyhaven.com/a/grass_medium_01) and [02](https://polyhaven.com/a/grass_medium_02), [Fir Sapling Medium](https://polyhaven.com/a/fir_sapling_medium).
- Beside the road where the trip begins: [Rock Moss Set 01](https://polyhaven.com/a/rock_moss_set_01), [Rock 09](https://polyhaven.com/a/rock_09), [Namaqualand Boulder 04](https://polyhaven.com/a/namaqualand_boulder_04), [Dead Tree Trunk 02](https://polyhaven.com/a/dead_tree_trunk_02), [Tree Stump 01](https://polyhaven.com/a/tree_stump_01), [Dry Branches Medium 01](https://polyhaven.com/a/dry_branches_medium_01), [Fern 02](https://polyhaven.com/a/fern_02), [Shrub 03](https://polyhaven.com/a/shrub_03), [Weed Plant 02](https://polyhaven.com/a/weed_plant_02), [Nettle Plant](https://polyhaven.com/a/nettle_plant), [Dandelion 01](https://polyhaven.com/a/dandelion_01), [Grass Bermuda 01](https://polyhaven.com/a/grass_bermuda_01).

By other artists, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), made smaller by `tools/landmark.py`, with the shade put into the colour:

- [Red Barn](https://sketchfab.com/3d-models/red-barn-906b74a1b8d7443eb66545dcc8a1b1c7) by volvor, without its decorations.
- [Old Boat](https://sketchfab.com/3d-models/none-a9ce4ca0cac14f448c72bb94ad193437) by donnichols.

## Your car

**CarConcept**, © 2024 Darmstadt Graphics Group GmbH, model and textures by Eric Chadwick, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Khronos' glTF Sample Assets](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/CarConcept). It's based on [Free Concept Car 004](https://sketchfab.com/3d-models/free-concept-car-004-public-domain-cc0-4cba124633eb494eadc3bb0c4660ad7e) by Unity Fan, public domain (CC0).

Changed: `tools/car.py` scaled it, left out the number plate, the emblem on the steering wheel and all of its textures (so none of Khronos' logos are in the game), took away about half of its triangles, and kept its painted shade as a number in each corner. The colours are ours.

**Ironvale GT 1969 - Muscle Coupe (Game-Ready)** by [TimBorozdin](https://sketchfab.com/3d-models/ironvale-gt-1969-muscle-coupe-game-ready-0972a5201ec442488b154b883cf88aa8), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Changed: `tools/ironvale.py` made it smaller (to 2.55 m between the axles), left out what nobody sees with everything shut, gave it fewer triangles, and took its colours and shade from its pictures into the corners. Its paint is ours.

## The birches

**Five Birch trees pack (lowpoly, LODs)** by LOLIPOP (lolipop_1707), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Sketchfab](https://sketchfab.com/3d-models/none-08fe5117138e4fdaa7ca440ef1201e07).

Changed: `tools/ready.py` took two of the five, with about half of their bark's triangles, made the leaves' picture smaller and less green, kept the bark's colour in the corners, and took pictures of them for far away.

## The pines

Grown with [webgpu-trees](https://github.com/jakobholmelund/webgpu-biome) by Jakob Holmelund (MIT): a Scots pine, 21 m tall, its crown 3.6 m to each side and starting at 12 m. Its pictures are CC0. **Those of its needles and its upper bark are AI-generated**, as its author says in [SOURCES.md](https://github.com/jakobholmelund/webgpu-biome/blob/main/packages/trees/assets/SOURCES.md); the lower bark is [Pine Bark](https://polyhaven.com/a/pine_bark) by Dimitrios Savva. `tools/ready.py` took its lightest model but one.

## The firs and the bushes

**Realistic fir trees pack (LODS, gameready)** by LOLIPOP (lolipop_1707), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Sketchfab](https://sketchfab.com/3d-models/realistic-fir-trees-pack-lods-gameready-f58e8b6d733e4b0586e5b7db847b89e7).

**Bush models pack (gameready, LODs)** by LOLIPOP (lolipop_1707), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Sketchfab](https://sketchfab.com/3d-models/none-f2d9ffd3e6a94cf0b9464ccd66a4c2f8).

Changed: `tools/ready.py` took three of the firs and one of the bushes, with fewer triangles, made the leaves' pictures smaller, kept the bark's colour in the corners, and took pictures of them for far away.
