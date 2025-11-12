use std::io;

fn read_number(prompt:&str) ->f64{
  loop{
    println!("{}", prompt);
    
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("读取失败");
    
    match input.trim().parse(){
      Ok(num)=>return num,
      Err(_)=>{
        println!("不是数字");
        continue;
      }
    }
  }
}

fn main() {
let num1=read_number("输入第一个变量");
let num2=read_number("输入第二个变量");
println!("两数字之和为{}", num1+num2);
}