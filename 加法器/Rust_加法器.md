# Rust_加法器

~~~rust
// 引入输入输出模块
// 定义函数读取数字，传入数字，传出数字
// 循环体内：
// 一个可变的字符串变量接受数字
// 如果可以强制转换成数字，直接return
// 如果不能，打印错误信息
// 继续循环
// 主函数内：
// 调用两次读取数字函数，传入提示信息
// 打印两个数字的和

use std::io;


fn get_number(prompt: &str)->f64{ //传入引用，意思是只是传给我看一眼，所有权不转移
    loop {
        println! ("{}",prompt);//{}是占位符

        let mut input = String::new(); //两个：：意思是从模块中调用方法，从实例对象调用方法使用.
        
        //从io模块的stdin函数获取标准输入句柄，调用read_line方法读取一行输入，存入input变量中
        //句柄理解为遥控器，可以操控，但不归属
        io::stdin().read_line(&mut input).expect("读取失败");//我期望这个读取操作成功，如果失败了，就显示'读取失败'并崩溃
        match input.trim().parse(){ //trim去掉前后空白，parse尝试把字符串转换成数字，作为整函数的返回值，不需要变量来接受
            Ok(num) => return num, //如果转换成功，返回数字
            Err(_) => {               //如果转换失败，打印错误信息，继续循环
                println!("数字错误");
                continue;
            }
        }
    }
}
fn main() {
    let num1 = get_number("传入第一个参数");
    let num2 = get_number("传入第二个参数");

    println!("两个数字的和是{}", num1+num2);
}
        


~~~

