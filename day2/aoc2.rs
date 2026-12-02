fn calc_dist(c1 : char, c2 : char) -> usize {
    if c1 == 'r' {
        if c2 == 'r' {return 6;}
        if c2 == 'o' {return 1;}
        if c2 == 'y' {return 2;}
        if c2 == 'g' {return 3;}
        if c2 == 'b' {return 4;}
        if c2 == 'v' {return 5;}
    } if c1 == 'o' {
        if c2 == 'r' {return 5;}
        if c2 == 'o' {return 6;}
        if c2 == 'y' {return 1;}
        if c2 == 'g' {return 2;}
        if c2 == 'b' {return 3;}
        if c2 == 'v' {return 4;}
    } if c1 == 'y' {
        if c2 == 'r' {return 4;}
        if c2 == 'o' {return 5;}
        if c2 == 'y' {return 6;}
        if c2 == 'g' {return 1;}
        if c2 == 'b' {return 2;}
        if c2 == 'v' {return 3;}
    } if c1 == 'g' {
        if c2 == 'r' {return 3;}
        if c2 == 'o' {return 4;}
        if c2 == 'y' {return 5;}
        if c2 == 'g' {return 6;}
        if c2 == 'b' {return 1;}
        if c2 == 'v' {return 2;}
    } if c1 == 'b' {
        if c2 == 'r' {return 2;}
        if c2 == 'o' {return 3;}
        if c2 == 'y' {return 4;}
        if c2 == 'g' {return 5;}
        if c2 == 'b' {return 6;}
        if c2 == 'v' {return 1;}
    } if c1 == 'v' {
        if c2 == 'r' {return 1;}
        if c2 == 'o' {return 2;}
        if c2 == 'y' {return 3;}
        if c2 == 'g' {return 4;}
        if c2 == 'b' {return 5;}
        if c2 == 'v' {return 6;}
    }
    return 0;
}

fn list_dist(chars : Vec<char>) -> usize {
    let mut prev : char = 'r';
    let mut count : usize = 0;
    for c in chars {
        count += calc_dist(prev, c);
        prev = c;
    }
    return count;
}

fn get_unique(chars : Vec<char>) -> [bool; 6] {
    let mut vals : [bool; 6] = [false; 6];
    for c in chars.iter() {
        if *c == 'r' {vals[0] = true;}
        if *c == 'o' {vals[1] = true;}
        if *c == 'y' {vals[2] = true;}
        if *c == 'g' {vals[3] = true;}
        if *c == 'b' {vals[4] = true;}
        if *c == 'v' {vals[5] = true;}
    }
    return vals;
}

fn pull_forward(t : char, chars : &[char], start : usize) -> Vec<char> {
    let mut count = start;
    for c in chars[start..].iter() {
        if *c == t {
            return [&chars[0..start], &[*c], &chars[start..count], &chars[count+1..]].concat();
        }
        count += 1;
    }
    return chars.to_vec();
}

fn num_to_col(i : usize) -> char {
    if i == 0 {return 'r';}
    if i == 1 {return 'o';}
    if i == 2 {return 'y';}
    if i == 3 {return 'g';}
    if i == 4 {return 'b';}
    if i == 5 {return 'v';}
    return 'r';
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let mut prev : char = 'r';
    let mut count : usize = 0;
    for c in input.chars() {
        count += calc_dist(prev, c);
        prev = c;
    }

    println!("Part 1: {count}");


    prev = 'r';
    let mut chars : Vec<char> = input.chars().collect();
    // for c in &chars {
    for i in 0..chars.len() {
        let colours = get_unique(chars[i..].to_vec());
        let mut max = ('r', 0);
        for i in 0..6 {
            if colours[i] {
                if calc_dist(prev, num_to_col(i)) > max.1 {
                    max = (num_to_col(i), calc_dist(prev, num_to_col(i)));
                }
            }
        }
        chars = pull_forward(max.0, &chars, i);
        prev = max.0;
    }

    for c in &chars {
        print!("{c}");
    }
    let len_in = input.chars().count();
    let len_out = chars.len();
    let valid = input.chars().count() == chars.len();
    if valid {println!("input and output length match: {len_in}");}
    else {
        println!("input and output length do not match:");
        println!("  input length: {len_in}");
        println!("  output length: {len_out}");
    }
    let dist = list_dist(chars);
    println!("Part 2: {dist}");
}
