use DualPassFareSync::Error;
use core::f64;
use std::io;

fn main() -> Result<(), Error>{
    let fare_bus: f64 = 6.30; 
    let fare_subway: f64 = 5.40; 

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

    let trips = (value_bus / fare_bus).floor();
    let week = (trips / 4.0).floor();

    let (value_bus, value_subway) = if value_bus % fare_bus != 0.0 {
        (trips * fare_bus, trips * fare_subway)
    } else {
        (value_bus, value_subway)
    };

    let change = amount - (value_bus + value_subway);

    println!("value: {:.2} | bus: {:.2} | subway: {:.2} | change: {:.2}", amount, value_bus, value_subway, change);
    println!("days: {} | weeks (approx.): {}", trips, week);

    Ok(())
}
