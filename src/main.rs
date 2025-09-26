use std::env;
use std::fs;

fn main(){

    let args: Vec<String> = env::args().collect();
    let path = if args.len()> 1{
        &args[1]

    }else{
        "."
    };

    match fs::read_dir(path){
        Ok(entries)=>{
            for entry in entries{
                if let Ok(entry) = entry{
                    println!("{}", entry.file_name().to_string_lossy());
                }
            }
        }
        Err(e) => eprintln!("error: {}",e)
    }
}