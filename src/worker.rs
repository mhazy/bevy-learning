use bevy::prelude::*;
use rand::Rng;

pub struct WorkerPlugin;

impl Plugin for WorkerPlugin {
    fn build(&self, app: &mut App) {
    }
}

#[derive(Component)]
pub struct Worker;

#[derive(Bundle)]
pub struct WorkerBundle {
    name: Name,
    worker: Worker,
    mesh: Mesh3d,
    material: MeshMaterial3d<StandardMaterial>,
    transform: Transform,
    picker: Pickable
}

#[derive(Component)]
pub struct SpawnWorkerCommand {
    pub location: Vec3,
    pub id: String
}

impl Command for SpawnWorkerCommand {
    fn apply(self, world: &mut World) {
        println!("Spawning {:?}", self.location);
        let mut rng = rand::rng();
        let mesh_handle =
            world.resource_scope(|_world, mut meshes: Mut<Assets<Mesh>>| {
                let cube = Cuboid::from_length(1.);
                meshes.add(cube)
            });

        let colour_material = world.resource_scope(
            |_world, mut materials: Mut<Assets<StandardMaterial>>| {
                let color = Color::hsl(rng.random_range(0.0..360.0), 1.0, 0.5);
                let factor = 200.0;
                let is_emissive = false; // rng.random_bool(0.8);
                if is_emissive {
                    materials.add(StandardMaterial {
                        base_color: color,
                        emissive: LinearRgba::rgb(color.to_srgba().red * factor, color.to_srgba().green * factor, color.to_srgba().blue * factor),
                        ..default()
                    })
                } else {
                    materials.add(StandardMaterial {
                        base_color: color,
                        ..default()
                    })
                }
            },
        );

        let worker_bundle = WorkerBundle {
            name: Name::new(format!("Worker {}", self.id)),
            worker: Worker,
            mesh: Mesh3d(mesh_handle),
            material: MeshMaterial3d(colour_material),
            transform: Transform::from_xyz(self.location.x, 0.5, self.location.z),
            picker: Pickable::default()
        };

        world.spawn(worker_bundle)
            .observe(on_over)
            .observe(on_out)
            .observe(on_click);
    }
}

fn on_click(
    _clicked: On<Pointer<Click>>,
    mut _commands: Commands
) {
    println!("Clicked!");
}

fn on_over(
    _over: On<Pointer<Over>>,
    mut _commands: Commands
) {
    // println!("Over {:?}", over);
}

fn on_out(
    _out: On<Pointer<Out>>
) {
    // println!("Out {:?}", out);
}