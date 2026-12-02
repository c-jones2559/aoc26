use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input1.txt").unwrap();

    for line in input.lines() {
        println!("{line}");
    }

    let mut arr: HashMap<&str, i64> = HashMap::new();

    for line in input.lines() {
        if line.is_empty() { continue; }
        let temp = arr.get(line).copied().unwrap_or(0);
        arr.insert(line, temp + 1);
    }

    let mut entries: Vec<_> = arr.iter().collect();
    entries.sort_by_key(|(_, v)| **v);

    for (k, v) in entries.iter().rev() {
        println!("{k}: {v}");
    }

    let mut p1 : i64 = 1;
    let mut p2 : i64 = 1;
    for i in 0..3 {
        p1 *= entries[i].0.parse::<i64>().unwrap();
        p2 *= entries[entries.len()-i-1].0.parse::<i64>().unwrap();
    }
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
}
