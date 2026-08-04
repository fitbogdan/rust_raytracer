mod vec3;
mod color;
mod ray;
mod hittable;
mod common;
mod interval;
mod camera;
use crate::camera::Camera;
use vec3::{Vec3,Point3,dot,unit_vector};
use hittable::{Hittable,HitRecord,HittableList,Sphere};


fn main() {
    //Image

    // let aspect_ratio = 16.0 / 9.0;
    // let image_width = 400 as i32;

    //The world
    let mut world = HittableList::new();

    world.add(Box::new(Sphere::new(Point3::new(0.0,0.0,-1.0), 0.5)));

    world.add(Box::new(Sphere::new(Point3::new(0.0,-100.5,-1.0), 100.0)));

    let mut cam = Camera::default();

    cam.aspect_ratio = 16.0/9.0;
    cam.image_width = 400 as i32;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.render(&world);
}
