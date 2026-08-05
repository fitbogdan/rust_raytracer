use crate::vec3::{Vec3, Point3, dot};
use crate::ray::Ray;
use crate::interval::Interval;
use crate::material::{Material, Lambertian};
use std::rc::Rc;


#[derive(Clone)]
pub struct HitRecord{
    pub p: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,

    //Rc stands for refference counted
    //So basically it allows multiple owners of the same value
    pub mat: Rc<dyn Material>,
}

impl HitRecord{
    fn set_face_normal(&mut self, r: Ray, outward_normal: Vec3){
        //Sets the hit record normal vector.
        //outward_normal is assumed to have unit length

        self.front_face = dot(&r.direction(), &outward_normal) < 0.0;
        self.normal = if self.front_face == true { outward_normal } else { -outward_normal }
    }

    pub fn new() -> HitRecord{
        HitRecord{
            p: Point3::new(0.0,0.0,0.0),
            normal: Vec3::new(0.0,0.0,0.0),
            t: 0.0,
            front_face: false,
            //Placeholder material, always overwritten by Hittable::hit() before it's ever read
            mat: Rc::new(Lambertian::default()),
        }
    }
}


pub trait Hittable{
    fn hit(&self, r: Ray, ray_t: Interval, rec: &mut HitRecord) -> bool;
}



#[derive(Clone)]
pub struct Sphere{
    center: Point3,
    radius: f64,
    mat: Rc<dyn Material>,
}

impl Sphere{
    pub fn new(c: Point3, r: f64, mat: Rc<dyn Material>) -> Sphere{
        Sphere{center: c, radius: r.max(0.0), mat: mat}
    }
}

impl Hittable for Sphere{
    fn hit(&self, r: Ray, ray_t: Interval, rec: &mut HitRecord) -> bool{
        //Vector from center of the sphere to the origin of the ray (0,0,0) for now
        let oc = self.center - r.origin();
        let a = r.direction().length_squared();
        let h = dot(&r.direction(), &oc);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = h*h - a*c;

        if discriminant < 0.0 {
            return false;
        }

        let sqrtdelta = discriminant.sqrt();


        //x1
        let mut root = (h - sqrtdelta) / a;
        
        if(!ray_t.surrounds(root)){
            //Try out x2 see if its in the interval
            root = (h+sqrtdelta) / a; 
            if(!ray_t.surrounds(root)){
                return false;
            }
        }



        //The T which gets us to the sphere, on the ray
        //Basically kinda like the sphere is t units away from the camera/origin of the ray
        rec.t = root;

        //The exact point where the ray hits the sphere
        rec.p = r.at(rec.t);


        
        //This is the regular normal that arises from the intersection point. 
        let outward_normal =   //The normalised normal vector which belongs to this point where the ray hit. - We use these to color the sphere
        (rec.p - self.center) //The normal vector = the vector which starts from the center and goes to the conact point.
        / self.radius; //Notice thats its normalised with /radius, because 
                  // to make a vector a unit vector, you take the vector and divide it by its length
                  // But because we know this is a normal vector of the sphere, we know its length is the radius.


        //We take the normal normal and flip it where it needs to be flipped
        /*
            Basically if dot of r, normal is < 0,
            It means that the ray and the normal are pointing in way too different directions (Meaning the normal is away from the ray)

            Which is good, it means its pointing more towards the origin of the ray.

            If the dor of r and normal is >= 0, it means the normal is pointing roughly where the ray is pointing

            Which happens on the second intersection point, the exit point of the ray, from the sphere,

            For now it doesn't matter, but we'll have glass sphere's in the future, and for those, the normals have to be towards the origin of the ray,

            Because of how glass reflects the lights.
        
        */
        rec.set_face_normal(r,outward_normal);
        rec.mat = self.mat.clone();
        return true;
    }
}











pub struct HittableList{
    pub objects: Vec<Box<dyn Hittable>>,    
}

impl HittableList{
    pub fn new() -> HittableList{
        HittableList{ objects: Vec::new() }
    }

    pub fn add(&mut self, object: Box<dyn Hittable>){
        self.objects.push(object);
    }

    pub fn clear(&mut self){
        self.objects.clear();
    }
}


impl Hittable for HittableList{
    fn hit(&self, r: Ray, ray_t: Interval, rec: &mut HitRecord) -> bool{
        let mut temp_rec = HitRecord::new();

        
        let mut hit_anything = false as bool;
        let mut closest_so_far = ray_t.max;
        

        for object in &self.objects{
            if object.hit(r, Interval::new(ray_t.min, closest_so_far), &mut temp_rec){
                hit_anything = true;
                closest_so_far = temp_rec.t;
                *rec = temp_rec.clone();
            }
        }


        return hit_anything;

    }
}