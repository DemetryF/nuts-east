use bevy::prelude::*;

pub struct FighterPlugin;

impl Plugin for FighterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fighter_missiles_vis);
    }
}

#[derive(SceneComponent, Clone, Default)]
#[require(FighterMissiles)]
pub struct Fighter;

impl Fighter {
    pub fn scene() -> impl Scene {
        bsn! {
            WorldAssetRoot({ GltfAssetLabel::Scene(0).from_asset("models/fighter.glb") })
        }
    }
}

#[derive(Component, Deref)]
pub struct FighterMissiles(pub [bool; 4]);

impl Default for FighterMissiles {
    fn default() -> Self {
        Self([true; 4])
    }
}

fn fighter_missiles_vis(
    missiles_state: Query<(Entity, &FighterMissiles), Changed<FighterMissiles>>,
    children: Query<&Children>,
    mut missiles: Query<(&Name, &mut Visibility)>,
) {
    for (id, fighter_missiles) in missiles_state {
        for id in children.iter_descendants(id) {
            let Ok((name, mut visibility)) = missiles.get_mut(id) else {
                continue;
            };

            let idx = {
                match name.as_str() {
                    "left2" => 0,
                    "left1" => 1,
                    "right1" => 2,
                    "right2" => 3,
                    _ => continue,
                }
            };

            *visibility = {
                if fighter_missiles[idx] {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            };
        }
    }
}
