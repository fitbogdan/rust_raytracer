use rand::rng;

pub const infinity: f64 = std::f64::INFINITY;
pub const pi: f64 = 3.1415926535897932385;


pub fn degrees_to_radians(degrees: f64) -> f64{
    return degrees * pi / 180.0;
}

pub fn random_double(mn: f64, mx: f64) -> f64{
    //Random f64 from [min,max)
    rand::thread_rng().gen_range(mn..mx)
}