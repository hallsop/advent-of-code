use std::collections::HashSet;
use std::collections::HashMap;
use std::fs;
use std::ops::Div;

fn append(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 1);
    let ret = disp.to_string() + &a[0].to_string();
    ret.parse::<usize>().unwrap()
}

fn multiply(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 1);
    disp * a[0]
}

fn divide(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 1);
    (disp as f32).div(a[0] as f32).floor() as usize
}

fn swap(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 2);
    let ret = disp.to_string().replace(&a[0].to_string(), &a[1].to_string());
    ret.parse::<usize>().unwrap()
}

fn oct(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 0);
    let ret: String = format!("{:o}", disp);
    ret.parse::<usize>().unwrap()
}

fn bksp(disp: usize, a: Vec<usize>) -> usize {
    assert_eq!(a.len(), 0);
    let mut disp_str = disp.to_string();
    disp_str.pop();
    if disp_str.len() == 0 {
        return 0;
    }
    disp_str.parse::<usize>().unwrap()
}

fn eval(disp: usize, instruction: (fn(usize, Vec<usize>) -> usize, Vec<usize>)) -> usize {
    instruction.0(disp, instruction.1.clone())
}

fn eval_2(disp: usize, instruction: (fn(usize, Vec<usize>) -> usize, Vec<usize>)) -> usize {
    let ans = instruction.0(disp, instruction.1.clone());
    if ans.to_string().len() > 4 {
        return disp;
    }
    ans
}

fn process(disp: usize, depth: usize, instructions: &[(fn(usize, Vec<usize>) -> usize, Vec<usize>)], seen: &mut HashSet<usize>, cache: &mut HashMap<(usize, usize), usize>, done: &mut HashSet<(usize, usize)>) {
    if depth == 0 {
        return;
    }
    if !done.contains(&(disp, depth)){
        done.insert((disp, depth));
    }
    else {
        return
    }
    for i in 0..instructions.len() {
        let ans = cache.get(&(disp, i));
        let next: usize;
        if ans.is_none() {
            next = eval_2(disp, instructions[i].clone());
            cache.insert((disp, i), next);
        }
        else {
            next = *ans.unwrap();
        }
        seen.insert(next.clone());
        process(next, depth-1, instructions, seen, cache, done);
    }
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day_05/input");
    let contents = fs::read_to_string(path).expect("error").replace("\n", "");

    let mut instructions: Vec<(fn(usize, Vec<usize>) -> usize, Vec<usize>)> = Vec::new();

    for raw_instruction in contents.split(' ') {
        let instruction = raw_instruction.replace('[', "").replace(']', "");
        if let Ok(n) = instruction.parse::<usize>() {
            instructions.push((append, vec![n]));
        }

        if instruction.contains('*') {
            let val = instruction.replace('*', "");
            let n = val.parse::<usize>();
            assert!(val.parse::<usize>().is_ok());
            instructions.push((multiply, vec![n.unwrap()]));
        }

        if instruction.contains('/') {
            let val = instruction.replace('/', "");
            let n = val.parse::<usize>();
            assert!(val.parse::<usize>().is_ok());
            instructions.push((divide, vec![n.unwrap()]));
        }

        if instruction.contains("->") {
            let vals = instruction.split("->").map(|n| n.parse::<usize>().unwrap()).collect::<Vec<usize>>();
            assert_eq!(vals.len(), 2);
            instructions.push((swap, vals));
        }

        if instruction.eq("oct") {
            instructions.push((oct, vec![]))
        }

        if instruction.eq("bksp") {
            instructions.push((bksp, Vec::new()))
        }
    }

    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(0);
    for i in 0..instructions.len() {
        for j in 0..instructions.len() {
            for k in 0..instructions.len() {
                let mut disp: usize = 0;
                disp = eval(disp, instructions[i].clone());
                seen.insert(disp);
                disp = eval(disp, instructions[j].clone());
                seen.insert(disp);
                disp = eval(disp, instructions[k].clone());
                seen.insert(disp);
            }
        }
    }
    let total: usize = seen.iter().sum();
    println!("Part 1: {}", total);

    let mut length = 1;

    let mut seen_2: HashSet<usize> = HashSet::new();
    let mut cache: HashMap<(usize, usize), usize> = HashMap::new();
    let mut done : HashSet<(usize, usize)> = HashSet::new();


    loop {
        length += 1;
        let len_seen = seen_2.len();
        let disp = 0;
        process(disp, length, &instructions, &mut seen_2, &mut cache, &mut done);
        if len_seen == seen_2.len() {
            break;
        }
    }

    let total_2: usize = seen_2.iter().sum();
    println!("Part 2: {}", total_2);

}