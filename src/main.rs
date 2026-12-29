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
        x_history: Vec<i32>,
        y_history: Vec<i32>,
}//particle

impl Particle {
    fn new(n: String, x: i32, y: i32, m: f32, vx: i32, vy: i32) -> Self {
        Particle {
            name: n,
            x: x,
            y: y,
            mass: m,
            vector_x: vx,
            vector_y: vy,
            x_history: Vec::new(),
            y_history: Vec::new(),
        }
    }
}

fn main() {
    //defining particles
    let mut particle_1 = Particle::new(String::from("test 1"), 0, 0, 0.0001, 1, 1);
    let mut particle_2 = Particle::new(String::from("test 2"), 10, 0, 2.0000, 0, 0);

    //a time constrained simulation of particle physics
    //simulating 10 frames
    for number in 1..10 {
        //add timing constraints to simulate seconds relative to calculations
        simulate_frame(number, &mut particle_1, &mut particle_2);
    }

    //debugging and info printing
    print_history(&mut particle_1, &mut particle_2);
    
}

fn simulate_frame(f: i32, p1: &mut Particle, p2: &mut Particle) {
    println!("\n#############################################");
    println!("Frame #{f}");
    println!("{} starting position: X:{} Y:{} ", p1.name, p1.x, p1.y);
    println!("{} starting position: X:{} Y:{} ", p2.name, p2.x, p2.y);

    println!("moving particles...");
    //add gravity calculation
    //adjust movement vectors
    //calculate new positions
    
    // f_g = -G(Mm/R^2)

    p1.x +=p1.vector_x;
    p1.y +=p1.vector_y;
    p1.x_history.push(p1.x);
    p1.y_history.push(p1.y);

    p2.x +=p2.vector_x;
    p1.y +=p2.vector_y;
    p2.x_history.push(p2.x);
    p2.y_history.push(p2.y);

    println!("{} ending position: X:{} Y:{} ",p1.name, p1.x, p1.y);
    println!("{} ending position: X:{} Y:{} ",p2.name, p2.x, p2.y);
}

fn print_history(p1: &mut Particle, p2: &mut Particle) {

    println!("\n############################\nAll Particle History\n############################");
    println!("\nParticle 1 History:");
    println!("X: {:?}", p1.x_history);
    println!("Y: {:?}", p1.y_history);

    println!("\nParticle 2 History:");
    println!("X: {:?}", p2.x_history);
    println!("Y: {:?}", p2.y_history);
}
