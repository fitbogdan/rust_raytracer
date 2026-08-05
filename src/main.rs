mod vec3;
mod color;
mod ray;
mod hittable;
mod common;
mod interval;
mod camera;
mod material;
use crate::camera::Camera;
use vec3::{Vec3,Point3,dot,unit_vector};
use hittable::{Hittable,HitRecord,HittableList,Sphere};
use std::rc::Rc;
use color::Color;
use material::{Lambertian, Metal};

fn main() {
    //Image

    // let aspect_ratio = 16.0 / 9.0;
    // let image_width = 400 as i32;

    //The world
    let mut world = HittableList::new();

    let material_ground = Rc::new(Lambertian::new(Color::new(0.8,0.8,0.0)));
    let material_center = Rc::new(Lambertian::new(Color::new(0.1,0.6,0.5)));
    let material_left = Rc::new(Metal::new(Color::new(0.8,0.8,0.8), 0.3));
    let material_right = Rc::new(Metal::new(Color::new(0.8,0.6,0.2), 1.0));


    world.add(Box::new(Sphere::new(Point3::new(0.0,-100.5,-1.0), 100.0, material_ground)));
    world.add(Box::new(Sphere::new(Point3::new(0.0,0.0,-1.2), 0.5, material_center)));
    world.add(Box::new(Sphere::new(Point3::new(-1.0,0.0,-1.0), 0.5, material_left)));
    world.add(Box::new(Sphere::new(Point3::new(1.0,0.0,-1.0), 0.5, material_right)));

    let mut cam = Camera::default();

    cam.aspect_ratio = 16.0/9.0;
    cam.image_width = 400 as i32;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.render(&world);
}
