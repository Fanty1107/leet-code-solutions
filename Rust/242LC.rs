fn is_anagram(s: String, t: String) -> bool{
    if s.len() != t.len() {return false;}
    let mut s_vec : Vec<char> = Vec::new();
    let mut t_vec : Vec<char> = Vec::new();
    for letter in s.chars(){
        s_vec.push(letter);
    }
    for letter in t.chars(){
        t_vec.push(letter);
    }
    s_vec.sort();
    t_vec.sort();
    if s_vec == t_vec{
        return true;
    }
    false
}
fn main() {
    let s = String::from("anagram");
    let t = String::from("margan");
    println!("{}",is_anagram(s, t));
}
