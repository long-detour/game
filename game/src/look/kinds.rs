//! For measuring only, never merged: leaves one kind of thing out of everything that's drawn.
//! `?try=nocars|noscans|notrees|nofar|noland|noblades`.

use super::{
    bend::CarMaterial, ground::GroundMaterial, leaves_out, plants::Far, plants::Leaves,
    scans::Scan, weather::Lit,
};
use bevy::{camera::visibility::VisibilitySystems, prelude::*};

pub fn plugin(app: &mut App) {
    for (word, hide) in [
        ("nocars", hide::<CarMaterial>.into_configs()),
        ("noscans", hide::<Lit<Scan>>.into_configs()),
        ("notrees", hide::<Lit<Leaves>>.into_configs()),
        ("nofar", hide::<Lit<Far>>.into_configs()),
        ("noland", hide::<Lit<GroundMaterial>>.into_configs()),
    ] {
        let wanted =
            move |mut out: Local<Option<bool>>| *out.get_or_insert_with(|| leaves_out(word));
        app.add_systems(
            PostUpdate,
            hide.run_if(wanted)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn hide<M: Material>(mut all: Query<&mut Visibility, With<MeshMaterial3d<M>>>) {
    for mut visible in &mut all {
        visible.set_if_neq(Visibility::Hidden);
    }
}
