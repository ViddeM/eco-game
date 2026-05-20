use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rand::RngExt;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let camera_and_light_transform = Transform::from_xyz(-8.0, 4.0, 8.0).looking_at(
        Vec3::new(MAP_WIDTH as f32 / 2.0, 0.0, MAP_HEIGHT as f32 / 2.0),
        Vec3::Y,
    );

    // Spawn a camera
    commands.spawn((Camera3d::default(), camera_and_light_transform));

    // Spawn a light
    commands.spawn((PointLight::default(), camera_and_light_transform));

    // Spawn a mesh
    let mesh = create_triangle_mesh();
    let mesh_handle: Handle<Mesh> = meshes.add(mesh);

    commands.spawn((
        Mesh3d(mesh_handle),
        MeshMaterial3d(
            materials.add(StandardMaterial::from_color(Color::linear_rgb(
                0.0, 1.0, 0.0,
            ))),
        ),
    ));
}

const MAP_WIDTH: u16 = 50;
const MAP_HEIGHT: u16 = 20;

fn create_triangle_mesh() -> Mesh {
    let mut verts = Vec::new();
    let mut norms = Vec::new();

    let mut rng = rand::rng();

    for z in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            let x = x as f32;
            let z = z as f32;

            // TODO: Use perlin noise
            let y = rng.random::<f32>() * 1.0;

            verts.push([x, y, z]);
            // TODO: Calculate "real" normals
            norms.push([0.0, 1.0, 0.0]);
        }
    }

    let ew = MAP_WIDTH - 1;
    let mut triangles = Vec::new();
    let num_squares = ((MAP_WIDTH - 1) * (MAP_HEIGHT - 1)) as u16;

    for i in 0..num_squares {
        let row = (i - (i % ew)) / ew;
        let col = i % ew;
        let row_start = MAP_WIDTH * row;

        let first = row_start + col;

        triangles.push(first);
        triangles.push(first + MAP_WIDTH);
        triangles.push(first + 1);

        triangles.push(first + MAP_WIDTH);
        triangles.push(first + MAP_WIDTH + 1);
        triangles.push(first + 1);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, verts)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norms)
    .with_inserted_indices(Indices::U16(triangles))
}
