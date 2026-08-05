use crate::vec3::{Point3,Vec3,random_on_hemisphere};
use crate::ray::Ray;
use crate::color::{Color, write_color};
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::common::infinity;
use crate::common::random_double;
use crate::common::degrees_to_radians;
use crate::vec3;
use crate::material::Material;


pub struct Camera{
    pub aspect_ratio: f64,
    pub image_width: i32,
    pub samples_per_pixel: i32,
    pub max_depth: i32,
    pub vfov: i32,
    pub lookFrom: Point3,
    pub lookAt: Point3,
    pub vup: Vec3,
    image_height: i32,
    camera_center: Point3,
    pixel00loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    pixel_samples_scale: f64,


}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            pixel_samples_scale: 1.0,
            max_depth: 10,
            vfov: 90,
            lookFrom: Point3::new(0.0,0.0,0.0),
            lookAt: Point3::new(0.0,0.0,-1.0),
            vup: Vec3::new(0.0,1.0,0.0),
            // Provide dummy data for the private fields. 
            // initialise() will overwrite these when render() is called!
            image_height: 0,
            camera_center: Point3::new(0.0, 0.0, 0.0),
            pixel00loc: Point3::new(0.0, 0.0, 0.0),
            pixel_delta_u: Vec3::new(0.0, 0.0, 0.0),
            pixel_delta_v: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}

impl Camera{

    fn initialise(&mut self){

        self.image_height = (self.image_width as f64 / self.aspect_ratio) as i32;
        self.image_height = if self.image_height < 1 { 1 } else { self.image_height };

        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

        self.camera_center = Point3::new(0.0,0.0,0.0);

        let focal_length = 1.0; //The mathematical z axis distance from camera to viewport
        let theta = degrees_to_radians(self.vfov as f64);
        let h = (theta/2.0).tan();

        let viewport_height = 2.0 * h * focal_length;
        let viewport_width = viewport_height * ((self.image_width as f64) / (self.image_height as f64));


        //Vectors across the viewport: horizontal edge & vertical edge
        let viewport_u = Vec3::new(viewport_width,0.0,0.0);
        let viewport_v = Vec3::new(0.0,-viewport_height,0.0);

        //Horizontal and vertical delta vectors (Distance from pixel to pixel)
        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        //Location of the upper left pixel, in 3D
        let viewport_upper_left = 
        self.camera_center    //(0,0,0)
        - Vec3::new(0.0,0.0,focal_length)   //Go towards the viewport
        - (viewport_v/2.0) //  We are at the middle, so we decrease half the height, to get to the top,
        - (viewport_u/2.0);//Same here


        self.pixel00loc = viewport_upper_left + 0.5*(self.pixel_delta_u + self.pixel_delta_v);


    }

    fn ray_color(r: Ray, depth: i32 ,world_obj:&dyn Hittable) -> Color{
        if depth <= 0{
            return Color::new(0.0,0.0,0.0);
        }


        let mut rec = HitRecord::new();
        if world_obj.hit(r,Interval::new(0.001,infinity),&mut rec){
                let mut scattered = Ray::new(&rec.p, &rec.normal);
                let mut attenuation = Color::new(0.0,0.0,0.0);

                if(rec.mat.scatter(r,&rec,&mut attenuation, &mut scattered)){
                    return attenuation * Self::ray_color(scattered, depth-1, world_obj);
                }

                return Color::new(0.0,0.0,0.0);

                // Adding the normal, so that we have a lambertian distribution of the rays
                // let direction = rec.normal + random_on_hemisphere(rec.normal); 
                // return Color::new(0.1,0.7,0.1)*Self::ray_color(Ray::new(&rec.p, &direction), depth-1, world_obj); //Bouncing
        }
            

        let unit_direction  = vec3::unit_vector(&r.direction());

        //Converting y from [-1, 1] to [0, 1]
        let a = 0.5*(unit_direction.y() + 1.0);

        (1.0-a) * Color::new(1.0,1.0,1.0) + a* Color::new(0.5,0.7,1.0)
    }

    fn sample_square() -> Vec3{
        Vec3::new(random_double() - 0.5, random_double() - 0.5, 0.0)
    }

    fn get_ray(&self, i: i32, j: i32) -> Ray{
        //Construct a camera ray (Origin = camera center)
        //And aim it at a random point around the pixel location i,j

        let offset = Self::sample_square();

        let pixel_sample = self.pixel00loc
                           + ((i as f64 + offset.x()) * self.pixel_delta_u)
                           + ((j as f64 + offset.y()) * self.pixel_delta_v);
        
        let ray_origin = self.camera_center;

        let ray_direction = pixel_sample - ray_origin;


        return Ray::new(&ray_origin, &ray_direction);

    }



    pub fn render(&mut self, world: &dyn Hittable){
        self.initialise();

        println!("P3\n{} {}\n255", self.image_width, self.image_height);

        for j in 0..self.image_height{
            eprint!("\r Scanlines remaining: {} ", self.image_height-j);
            // std::thread::sleep(std::time::Duration::from_millis(20));
            for i in 0..self.image_width{
                let mut pixel_color = Color::new(0.0,0.0,0.0);

                for sample in 0 .. self.samples_per_pixel{
                    let r = self.get_ray(i,j);
                    pixel_color += Self::ray_color(r, self.max_depth, world);
                }


                write_color(&(self.pixel_samples_scale * pixel_color));

            }
        }

        eprint!("\rDone                            ");
    }



}