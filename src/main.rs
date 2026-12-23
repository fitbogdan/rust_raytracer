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
use std::{rc::Rc, thread};
use color::Color;
use material::{Lambertian, Metal,Dielectric};
use common::{pi,random_double,random_double_range};

fn main() {
    //Image

    // let aspect_ratio = 16.0 / 9.0;
    // let image_width = 400 as i32;

    //The world
    let mut world = HittableList::new();


    // let R = (pi/4.0).cos();

    let material_ground = Rc::new(Lambertian::new(Color::new(0.8,0.8,0.0)));
    let material_center = Rc::new(Lambertian::new(Color::new(0.1,0.2,0.5)));
    let material_left = Rc::new(Metal::new(Color::new(0.8,0.8,0.8),2.0));
    let material_right = Rc::new(Metal::new(Color::new(0.8,0.6,0.2),2.0));
    let material_test = Rc::new(Lambertian::new(Color::new(1.0,0.0,0.0)));


    // let material_left = Rc::new(Dielectric::new(1.50));
    // let material_bubble = Rc::new(Dielectric::new(1.0/1.50));
    // let material_right = Rc::new(Metal::new(Color::new(0.8,0.6,0.2), 1.0));

    world.add(Box::new(Sphere::new(Point3::new(0.0,-100.5,-1.0), 100.0, material_ground)));
    world.add(Box::new(Sphere::new(Point3::new(0.0,0.0,-1.2), 0.5, material_center)));
    world.add(Box::new(Sphere::new(Point3::new(-1.0,0.0,-1.0), 0.5, material_left)));
    // world.add(Box::new(Sphere::new(Point3::new(-1.0,0.0,-1.0), 0.4, material_bubble)));
    world.add(Box::new(Sphere::new(Point3::new(1.0,0.0,-1.0), 0.5, material_right)));

    world.add(Box::new(Sphere::new(Point3::new(0.9,0.0,-0.5),0.2, material_test)));











    let mut cam = Camera::default();

    cam.aspect_ratio = 16.0/9.0;
    cam.image_width = 400 as i32;
    cam.samples_per_pixel = 20;
    cam.max_depth = 10;
    // cam.vfov     = 20;
    // cam.lookFrom = Point3::new(13.0,2.0,3.0);
    // cam.lookAt   = Point3::new(0.0,0.0,0.0);
    // cam.vup      = Vec3::new(0.0,1.0,0.0);

    // cam.defocus_angle = 0.6;
    // cam.focus_dist    = 10.0;

    cam.render(&world);


    /*
        Rough idea of splitting it into 4 threads:
        
        thread::spawn( || {
            cam.render_thread(&world, 0,0,200,355)
        }
        );

        thread::spawn( || {
            cam.render_thread(&world, 0,355,200,711)
        }
        );

        thread::spawn( || {
            cam.render_thread(&world, 200,0,400,355)
        }
        );
    
        thread::spawn( || {
            cam.render_thread(&world, 200,355,400,711)
        }
        );
    */
}







    // let R = (pi/4.0).cos();

    // let material_ground = Rc::new(Lambertian::new(Color::new(0.8,0.8,0.0)));
    // let material_center = Rc::new(Lambertian::new(Color::new(0.1,0.6,0.5)));
    // let material_left = Rc::new(Dielectric::new(1.50));
    // let material_bubble = Rc::new(Dielectric::new(1.0/1.50));
    // let material_right = Rc::new(Metal::new(Color::new(0.8,0.6,0.2), 1.0));

    // world.add(Box::new(Sphere::new(Point3::new(0.0,-100.5,-1.0), 100.0, material_ground)));
    // world.add(Box::new(Sphere::new(Point3::new(0.0,0.0,-1.2), 0.5, material_center)));
    // world.add(Box::new(Sphere::new(Point3::new(-1.0,0.0,-1.0), 0.5, material_left)));
    // world.add(Box::new(Sphere::new(Point3::new(-1.0,0.0,-1.0), 0.4, material_bubble)));
    // world.add(Box::new(Sphere::new(Point3::new(1.0,0.0,-1.0), 0.5, material_right)));



    //Scene with fov90:
    // let material_left = Rc::new(Lambertian::new(Color::new(0.0,0.0,0.1)));
    // let material_right = Rc::new(Lambertian::new(Color::new(1.0,0.0,0.0)));

    // world.add(Box::new(Sphere::new(Point3::new(-R, 0.0, -1.0), R, material_left)));
    // world.add(Box::new(Sphere::new(Point3::new(R, 0.0, -1.0), R, material_right)));




    // let mut cam = Camera::default();

    // cam.aspect_ratio = 16.0/9.0;
    // cam.image_width = 400 as i32;
    // cam.samples_per_pixel = 100;
    // cam.max_depth = 50;
    // cam.vfov = 20;
    // cam.lookFrom = Point3::new(-2.0, 2.0, 1.0);
    // cam.lookAt = Point3::new(0.0, 0.0, -1.0);
    // cam.vup = Vec3::new(0.0, 1.0, 0.0);

    // cam.defocus_angle = 10.0;
    // cam.focus_dist = 3.4;





    //That final more complex scene:
    // for a in -11..11{
    //     for b in -11..11{
    //         let choose_mat = random_double();
    //         let center = Point3::new(a as f64+0.9*random_double(), 0.2, b as f64+0.9*random_double());


    //         if (center - Point3::new(4.0,0.2,0.0)).length() > 0.9 {

    //             if choose_mat < 0.8 {
    //                 let albedo = Color::random() * Color::random();
    //                 let sphere_material = Rc::new(Lambertian::new(albedo));
    //                 world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
    //             }

    //             else if choose_mat < 0.95{
    //                 let albedo = Color::random_range(0.5,1.0);
    //                 let fuzz = random_double_range(0.0,0.5);
    //                 let sphere_material = Rc::new(Metal::new(albedo, fuzz));

    //                 world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
    //             }

    //             else {
    //                 let sphere_material = Rc::new(Dielectric::new(1.5));
    //                 world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
    //             }
    //         }
    //     }
    // }

    // let material1 = Rc::new(Dielectric::new(1.5));
    // world.add(Box::new(Sphere::new(Point3::new(0.0,1.0,0.0), 1.0, material1)));

    // let material2 = Rc::new(Lambertian::new(Color::new(0.4,0.2,0.1)));
    // world.add(Box::new(Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, material2)));


    // let material3 = Rc::new(Metal::new(Color::new(0.7,0.6,0.5), 0.0));
    // world.add(Box::new(Sphere::new(Point3::new(4.0,1.0,0.0), 1.0, material3)));



    // let mut cam = Camera::default();

    // cam.aspect_ratio      = 16.0 / 9.0;
    // cam.image_width       = 400;
    // cam.samples_per_pixel = 10;
    // cam.max_depth         = 10;

    // cam.vfov     = 20;
    // cam.lookFrom = Point3::new(13.0,2.0,3.0);
    // cam.lookAt   = Point3::new(0.0,0.0,0.0);
    // cam.vup      = Vec3::new(0.0,1.0,0.0);

    // cam.defocus_angle = 0.6;
    // cam.focus_dist    = 10.0;

    // END OF HEAVY SCENE