use DualPassFareSync::Error;
use core::f64;
use std::io;

fn main() -> Result<(), Error>{
    let fare_bus: f64 = 6.30/2.0; //student pay half
    let fare_subway: f64 = 5.40/2.0; //student pay half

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

    let value_bus: f64 = amount / (1.0 + (fare_subway / fare_bus));
    let value_subway: f64 = amount / (1.0 + (fare_bus / fare_subway)); 

    println!("value: {:.2} | bus: {:.2} | subway: {:.2}", amount, value_bus, value_subway);

    Ok(())
}
