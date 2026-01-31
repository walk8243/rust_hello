pub fn main() {
    println!("▼▼▼ 繰り返し ▼▼▼");

    // 【for】 0から4まで（5回）繰り返す
    // 0..5 は「0以上 5未満」という意味です
    println!("--- カウントダウン開始 ---");
    for i in 0..5 {
        println!("番号: {}", i);
    }

    // 【loop】 無限ループ（サーバーなどで使う）
    let mut count = 0;
    println!("--- 処理開始 ---");
    loop {
        count += 1;
        println!("{}回目", count);

        if count == 3 {
            println!("終了します");
            break; // ループを抜ける
        }
    }

    println!("▲▲▲ 繰り返し ▲▲▲");
    println!("");
}
