use std::{collections::HashMap, fs::File, io::Read};


fn main (){
    let numbers = readfile();

    let output = three_most_common(&numbers);
    let output2 = three_least_common(&numbers);

    let answer1 = mult_list(output);
    let answer2 = mult_list(output2);

    println!("answer to part a {:#?}", answer1);
    println!("answer to part b {:#?}", answer2);

}

// Source - https://stackoverflow.com/q/72484713
// Retrieved 2026-12-01, License - CC BY-SA 4.0
fn readfile() -> Vec<i32>{
    let mut file = File::open("2026/data.txt").expect("Can't open file!");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Unable to read to line.");

    let mut vec_numbers = Vec::<i32>::new();
    for line in contents.lines().into_iter(){
        vec_numbers.push(line.parse::<i32>().unwrap());
    }
    vec_numbers
}
    


fn three_most_common (list: &Vec<i32>) -> Vec<i32>{
    let mut hash_map: HashMap<i32, i32> = HashMap::new();
    let mut list_of_three: Vec<i32> = vec![];

    for number in list.iter(){
        if hash_map.contains_key(number){
            let k = hash_map[&number];
            hash_map.insert(*number, k + 1);
        }else{
            hash_map.insert(*number, 1);
        }
    }

    // sort the hashmap
    let mut sorted_map: Vec<_> = hash_map.iter().collect();
    sorted_map.sort_by_key(|a| a.1);
    sorted_map.reverse();

    let mut just_key_array: Vec<i32> = vec![];
    for (k , v) in sorted_map{
        just_key_array.push(*k);
    }

    for i in 1..3{
        list_of_three.push(just_key_array[i]);
    }

    list_of_three
}

fn three_least_common (list: &Vec<i32>) -> Vec<i32>{
    let mut hash_map: HashMap<i32, i32> = HashMap::new();
    let mut list_of_three: Vec<i32> = vec![];

    for number in list.iter(){
        if hash_map.contains_key(number){
            let k = hash_map[&number];
            hash_map.insert(*number, k + 1);
        }else{
            hash_map.insert(*number, 1);
        }
    }

    // sort the hashmap
    let mut sorted_map: Vec<_> = hash_map.iter().collect();
    sorted_map.sort_by_key(|a| a.1);
    sorted_map.reverse();

    let mut just_key_array: Vec<i32> = vec![];
    for (k , v) in sorted_map{
        just_key_array.push(*k);
    }

    for i in (just_key_array.len()-3)..(just_key_array.len()){
        list_of_three.push(just_key_array[i]);
    }

    list_of_three
}

fn mult_list(numbers:Vec<i32>) -> i32{
    let mut mult = 1;
    for number in numbers.iter(){
        mult *= number;
    }
    mult
}