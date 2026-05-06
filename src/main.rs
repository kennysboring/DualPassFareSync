use DualPassFareSync::Error;
use core::f64;
use std::io;

fn main() -> Result<(), Error>{
    let fare_bus: f64 = 6.30; 
    let fare_subway: f64 = 5.40; 

    let mut input: String = String::new();
    println!("Enter balance bus: ");
    let _ = io::stdin().read_line(&mut input).map_err(|_| Error::ReadError);

    let balance_bus: f64 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Enter a valid number");
            return Err(Error::ReadError);
    }
    }; 
    input.clear();

    println!("Enter balance subway: ");
    let _ = io::stdin().read_line(&mut input).map_err(|_| Error::ReadError);

    let balance_subway: f64 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Enter a valid number");
            return Err(Error::ReadError);
    }
    }; 
    input.clear();

    println!("Enter load amount: ");
    let _ = io::stdin().read_line(&mut input).map_err(|_| Error::ReadError);

    let amount: f64 = match input.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Enter a valid number");
            return Err(Error::ReadError);
    }
    }; 

    let total = amount + balance_bus + balance_subway;
    let trips = (total / (fare_bus + fare_subway)).floor();

    let week = (trips/4.0).floor();
    
    let recharge_bus    = (trips * fare_bus)    - balance_bus;
    let recharge_subway = (trips * fare_subway) - balance_subway;
    
    let change = amount - (recharge_bus + recharge_subway);

    println!("value: {:.2} | bus: {:.2} | subway: {:.2} | change: {:.2}", amount, recharge_bus, recharge_subway, change);
    println!("days: {} | weeks (approx.): {}", trips, week);

    Ok(())
}
