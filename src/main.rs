use commander::Commander;
use context_reg::*;
use std::io;
use commander;
use std::env;



fn main() {
    let mut reg_key = String::new();
    let mut input_path = String::new();
    let mut file_name = String::new();
    let mut dir_name = String::new();
    let mut bg_name = String::new();
    let flag;
    if env::args().len() <= 1 {
         println!("请输入注册表key：");
        io::stdin().read_line(&mut reg_key).expect("input error");

        println!("请输入应用路径：");
        io::stdin().read_line(&mut input_path).expect("input error");

        println!("请输入文件右键菜单名：");
        io::stdin().read_line(&mut file_name).expect("input error");

        println!("请输入文件夹右键菜单名：");
        io::stdin().read_line(&mut dir_name).expect("input error");

        println!("请输入空白处右键菜单名：");
        io::stdin().read_line(&mut bg_name).expect("input error");

        let mut input_flag = String::new();
        println!("请输入要注册的右键菜单项：0不注册 1 注册文件 2 注册文件夹 3 注册文件和文件夹 4 注册空白处 5 注册空白和文件  6 注册空白和文件夹 7 注册所有项");
        io::stdin().read_line(&mut input_flag).expect("input error");
        flag = input_flag.trim().parse::<i32>().unwrap();
    } else {
        let command = Commander::new()
        .option_str("-r, --regKey", "regKey", Some("NewKey".to_string()))
        .option_str("-c, --cmdPath", "cmdPath", Some("NewKeyPath".to_string()))
        .option_str("-f, --fileName", "fileName", Some("Open".to_string()))
        .option_str("-d, --dirName", "dirName", Some("Open".to_string()))
        .option_str("-b, --bgName", "bgName", Some("Open".to_string()))
        .option_str("-g, --flag", "bgName", Some("Open".to_string()))
        .parse_env_or_exit();

        reg_key = command.get_str("regKey").expect("regKey");
        input_path = command.get_str("c").expect("cmdPath");
        file_name = command.get_str("f").expect("fileName");
        dir_name = command.get_str("d").expect("dirName");
        bg_name = command.get_str("b").expect("bgName");
        let flag_str = command.get_str("g").expect("bgName");
        flag = flag_str.parse::<i32>().unwrap();
    }
   
    if flag & 0b1 == 0b1 {
        reg_file_command(&reg_key, &input_path, &file_name);
    }


    if flag & 0b10 == 0b10 {
        reg_dir_command(&reg_key, &input_path, &dir_name);
    }

    if flag & 0b100 == 0b100 { 
        reg_bg_command(&reg_key, &input_path, &bg_name);
    }
}
