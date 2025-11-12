# Rust_猜数字

* ~~~markdown
    算法步骤描述：
    引入必要的库：随机数生成、比较排序、输入输出。
    定义主函数main。
    打印游戏开始提示。
    生成一个1到100之间的随机整数作为秘密数字。
    初始化尝试次数计数器为0。
    进入一个无限循环：
    a. 提示用户输入一个猜测数字。
    b. 从标准输入读取一行输入，存入一个字符串变量。
    c. 将字符串转换为无符号32位整数，如果转换失败则提示用户重新输入，并跳过本次循环的剩余步骤。
    d. 尝试次数加1。
    e. 将猜测的数字与秘密数字进行比较：
    如果猜测的数字小于秘密数字，提示用户“太小了”。
    如果猜测的数字大于秘密数字，提示用户“太大了”。
    如果相等，则恭喜用户，并显示尝试次数，然后退出循环。
    f. 每次比较后打印分隔线，以便区分每次猜测。
    当用户猜中数字，退出循环，程序结束。
    ~~~

* 首先在`Cargo.toml`中添加依赖

    ```
    [package]
    name = "猜数字"
    version = "0.1.0"
    edition = "2021"
    
    [dependencies]
    rand = "0.8.5"
    ```

    完整的猜数字游戏代码（35行）

    ```
    use rand::Rng; //第一个rand小写
    use std::cmp::Ordering;
    use std::io;
    
    fn main(){
        println!("start");
    
        let secret = rand::thread_rng().gen_range(1..=100);//从rand库中调用线程随机数生成器，生成1到100的随机数
        let mut attempt = 0; //可变
    
        loop {
            println!("give me a number:");
    
            let mut input =String::new();//准备白纸，用来接收用户输入
            io::stdin().read_line(&mut input).expect("输入错误");//输入检查，调用io库的标准输入函数读取一行内容到input中
    
            let input:u32 = match input.trim().parse() {//调用trim函数去掉输入的空白字符，再调用parse函数将字符串转换为数字，用match进行错误处理，后面还需要用，所以需要一个变量来接受。
                Ok(num)=> num,
                Err(_)=> {
                    println!("请输入一个有效的数字");
                    continue;
                }
    
            };
            attempt += 1;
    
            match input.cmp(&secret) { //cmp是比较函数，返回一个Ordering枚举类型，有Less、Greater、Equal三个值，必须大写
                Ordering::Less => println!("小了"), //必须要带Ordering，否则会报错找不到Less等值
                Ordering::Greater=>println!("大了"), 
                Ordering::Equal=>{
                    println!("got it in {}", attempt);
                    break;
                }
            }
    
            println!("------------------------");
    
                
            }
    
    
    
            }
    
    
    ```