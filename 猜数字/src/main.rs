use rand::Rng;
use std::io;
use std::cmp::Ordering;

fn main(){
	println!("start");
	let secret = rand::thread_rng().gen_range(1..=100);
	let mut attempt = 0;
	
    loop{
    println!("give me a number");

    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("wrong input");

    let input:u32 = match input.trim().parse() {
    	Ok(num)=>num,
    	Err(_)=>{
    		println!("not number");
    		continue;
    	}
    };
    
    attempt += 1;
    
    match input.cmp(&secret){
    	Ordering::Less=>println!("Less"),
    	Ordering::Greater=>println!("Greater"),
    	Ordering::Equal=>{
    		println!("get it in {}", attempt);
    		break;
    		}
    }
    println!("------------------------");
	}
	
	
}