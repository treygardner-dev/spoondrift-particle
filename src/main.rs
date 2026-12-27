/*
 * spoondrift-particle: this projects goal is to simulate the physics of a single particle
 * travelling near another particle in a frictionless environment
 *
 * developer: Trey Gardner
 * date: 12/26/26
 */

//structs
struct Particle {
        name: String,
        x: i32, //1 pixel = 1 meter
        y: i32, //1 pixel = 1 meter
        mass: f32,//in kilograms
        vector_x: i32,//in m/s
        vector_y: i32,//in m/s
}//particle


fn main() {
    //defining particles
    let mut particle_1 = create_particle(String::from("test 1"), 0, 0, 0.0001, 1, 1);
    let mut particle_2 = create_particle(String::from("test 2"), 10, 0, 2.0000, 1, 1);

    //a time constrained simulation of particle physics
    loop {
        simulate_frame(&mut particle_1, &mut particle_2);
    }
}

fn create_particle(n: String, x: i32, y: i32, m: f32, vx: i32, vy: i32) -> Particle {
    Particle {
        name: n,
        x: x,
        y: y,
        mass: m,
        vector_x: vx,
        vector_y: vy,
    }
}

fn simulate_frame(p1: &mut Particle, p2: &mut Particle) {
    println!("particle 1 starting position: X:{0} Y:{1} ", p1.x, p1.y);
    println!("particle 2 starting position: X:{0} Y:{1} ", p2.x, p2.y);

    println!("moving particles...");
    
    p1.x +=1;
    p1.y +=1;

    println!("particle 1 ending position: X:{0} Y:{1} ", p1.x, p1.y);
    println!("particle 2 ending position: X:{0} Y:{1} ", p2.x, p2.y);
}
