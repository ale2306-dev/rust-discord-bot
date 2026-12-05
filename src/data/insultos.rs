use std::fs;

pub fn get_insulto()->String{
    let file = match fs::read_to_string("insultos.txt"){
        Ok(res)=>res,
        Err(err)=>panic!("Error: {}",err),
    };

    let insultos = file.lines()
        .filter(|linea| !linea.is_empty())
        .collect::<Vec<&str>>();

    let insulto = insultos[rand::random_range(0..insultos.len())].to_string();

    return insulto;
}
