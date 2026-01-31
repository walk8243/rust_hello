pub fn main() {
    println!("▼▼▼ 型 ▼▼▼");

    // 型を書かなくても、右側を見て「これは整数(i32)だな」と推論してくれる
    let x = 10; 

    // 明示的に書くこともできる（i32 = 32ビット整数）
    let y: i32 = 20;

    // 小数点（f64）
    let pi = 3.14;

    // 真偽値（bool）
    let is_active = true;

    println!("x: {}, y: {}, pi: {}, active: {}", x, y, pi, is_active);

    println!("▲▲▲ 型 ▲▲▲");
    println!("");
}
