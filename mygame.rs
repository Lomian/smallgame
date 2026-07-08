use std::io;
use rand::RngExt;

fn kor() {
    println!("easter egg!")
}

fn main() {
    
    
    let mut input = String::new();
    
    let mut treasure = 0;
    
    let mut depth = 0;
    
    
    loop  {
        input.clear();
        depth += 1;
        println!("▉{}. ", depth);
        
        io::stdin()
        .read_line(&mut input)
        .expect("failed to read input");
        
        
        let mut rng = rand::rng();
        let mut g = rng.random_range(1..=5);
        let mut d = rng.random_range(1..=20);
        
        
        
        
        
        
        if input.trim().is_empty() {
        
        let a = rng.random_range(1..=10);
        let b = rng.random_range(1..=10);
        
        //println!("{}, {}", a, b);
        } 
        
        else if input.trim() == "mine" {
       
        
       
        
        
        if d == 1 {
            println!("you exploded!");
            println!("you died with {} treasure", treasure);
            break;
            }
        else {
        
                if g == 5 {
                    println!("found treasure!");
                  treasure += 1;
                  
                  
                    
                }
                else {
                    println!("found nothing!");
                    
                } 
            }
            
        }
        else if input.trim() == "balance" {
            
            println!("you have {} treasure", treasure);
        }
        
        if depth == 100 {
            
            println!("second layer!");
            let mut d = rng.random_range(1..=15);
            
        }
        
            
        }
        
        
        
        
        
        
    
    }
    
    
    
    
    
    
    
    
    
    
    
    






