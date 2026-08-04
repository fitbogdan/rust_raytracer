mod vec3;
mod color;
mod ray;
mod hittable;
mod common;
mod interval;
// use crate::vec3;
use vec3::{Vec3,Point3,dot,unit_vector};
use hittable::{Hittable,HitRecord,HittableList,Sphere};
use common::{pi,infinity,degrees_to_radians};
use color::write_color;
use color::Color;
use ray::Ray;
use interval::Interval;

// let aspect_ratio = 16.0/9.9 as f64;

fn hit_sphere(center: Point3, radius: f64, r: Ray) -> f64{
    let oc = center - r.origin();
    /*

    Original:
    //at^2 + bt + c = 0
    let a = dot(&r.direction(), &r.direction());
    let b = -2.0 * dot(&r.direction(), &oc);
    let c = dot(&oc,&oc) - radius*radius;
    let discriminant = b*b - 4 as f64 *a*c;

    //No solutions to delta
    if discriminant < 0.0{
        return -1.0;
    }
    else{

        //Taking only the first solution,
        //Where there are 2 sols, the positive one is the one where the ray
        //Intersects the sphere on the other side, the non visible side from the camera
        return (-b - discriminant.sqrt()) / (2.0 * a);
    }
    */
    //Optimized:
    let a = r.direction().length_squared();
    let h = dot(&r.direction(), &oc);
    let c = oc.length_squared() - radius * radius;
    let discriminant = h*h - a*c;

    if discriminant < 0.0{
        return -1.0;
    }

    else{
        return (h - discriminant.sqrt()) / a;
    }

}


fn ray_color(r: Ray, world_obj:&dyn Hittable) -> Color{
    // let t = hit_sphere(Point3::new(0.0,0.0,-1.0), 0.5, r);

    // if t > 0.0{
    //     let N = unit_vector(&(r.at(t) - Vec3::new(0.0,0.0,-1.0)));

    //     let facing = 0.5* (N.z() + 1.0);
    //     return Color::new(facing, 0.0,0.0);
    //     // return 0.5*Color::new(N.x()+1.0, N.y()+1.0, N.z()+1.0);
    // }
   let mut rec = HitRecord::new();
   if world_obj.hit(r,Interval::new(0.0,infinity),&mut rec){
        return 0.5*(rec.normal + Color::new(1.0,1.0,1.0))
   }
    

    let unit_direction  = vec3::unit_vector(&r.direction());

    //Converting y from [-1, 1] to [0, 1]
    let a = 0.5*(unit_direction.y() + 1.0);

    (1.0-a) * Color::new(1.0,1.0,1.0) + a* Color::new(0.5,0.7,1.0)
}

fn main() {
    //Image

    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400 as i32;
    let image_height = (image_width as f64 / aspect_ratio) as i32;
    let image_height = if image_height < 1 { 1 } else { image_height };

    //The world
    let mut world = HittableList::new();

    world.add(Box::new(Sphere::new(Point3::new(0.0,0.0,-1.0), 0.5)));

    world.add(Box::new(Sphere::new(Point3::new(0.0,-100.5,-1.0), 100.0)));


    //Camera
    let focal_length = 1.0; //The mathematical z axis distance from camera to viewport
    let viewport_height = 2.0;
    let viewport_width = viewport_height * ((image_width as f64) / (image_height as f64));

    let camera_center = Point3::new(0.0,0.0,0.0);

    //Vectors across the viewport: horizontal edge & vertical edge
    let viewport_u = Vec3::new(viewport_width,0.0,0.0);
    let viewport_v = Vec3::new(0.0,-viewport_height,0.0);

    //Horizontal and vertical delta vectors (Distance from pixel to pixel)
    let pixel_delta_u = viewport_u / image_width as f64;
    let pixel_delta_v = viewport_v / image_height as f64;

    //Location of the upper left pixel, in 3D
    let viewport_upper_left = 
    camera_center    //(0,0,0)
    - Vec3::new(0.0,0.0,focal_length)   //Go towards the viewport
    - (viewport_v/2.0) //  We are at the middle, so we decrease half the height, to get to the top,
    - (viewport_u/2.0);//Same here


    let pixel00loc = viewport_upper_left + 0.5*(pixel_delta_u + pixel_delta_v);



    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height{
        eprint!("\r Scanlines remaining: {} ", image_height-j);
        // std::thread::sleep(std::time::Duration::from_millis(20));
        for i in 0..image_width{

            let pixel_center = pixel00loc + (pixel_delta_u * i as f64) + (pixel_delta_v * j as f64);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(&camera_center, &ray_direction);
            // let pixel_color = Color::new(i as f64 / (image_width-1) as f64, i as f64 / (image_width-1) as f64, 0 as f64);
            let pixel_color = ray_color(r, &world);

            write_color(&pixel_color);

        }
    }

    eprint!("\rDone                            ");
}
