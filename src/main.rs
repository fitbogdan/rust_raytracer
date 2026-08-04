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





// let aspect_ratio = 16.0/9.9 as f64;

// fn hit_sphere(center: Point3, radius: f64, r: Ray) -> f64{
//     let oc = center - r.origin();
//     /*

//     Original:
//     //at^2 + bt + c = 0
//     let a = dot(&r.direction(), &r.direction());
//     let b = -2.0 * dot(&r.direction(), &oc);
//     let c = dot(&oc,&oc) - radius*radius;
//     let discriminant = b*b - 4 as f64 *a*c;

//     //No solutions to delta
//     if discriminant < 0.0{
//         return -1.0;
//     }
//     else{

//         //Taking only the first solution,
//         //Where there are 2 sols, the positive one is the one where the ray
//         //Intersects the sphere on the other side, the non visible side from the camera
//         return (-b - discriminant.sqrt()) / (2.0 * a);
//     }
//     */
//     //Optimized:
//     let a = r.direction().length_squared();
//     let h = dot(&r.direction(), &oc);
//     let c = oc.length_squared() - radius * radius;
//     let discriminant = h*h - a*c;

//     if discriminant < 0.0{
//         return -1.0;
//     }

//     else{
//         return (h - discriminant.sqrt()) / a;
//     }

// }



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
    cam.samples_per_pixel = 10;

    cam.render(&world);
}
