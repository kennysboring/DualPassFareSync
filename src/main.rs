use DualPassFareSync::Error;
use core::f64;
use std::{f32::consts::E, io};

fn main() -> Result<(), Error>{
    let fare_bus: f32 = 6.30/2.0; //student pay half
    let fare_subway: f32 = 5.40/2.0; //student pay half

    let mut input: String = String::new();
    println!("Enter load amount: ");
    let _ = io::stdin().read_line(&mut input).map_err(|_| Error::ReadError);

    let amount: f64 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Enter a valid number");
            return Err(Error::ReadError);
    }
    }; 
    Ok(())
    
}
