use std::collections::HashMap; // 👈 これが必要

pub fn main() {
	println!("▼▼▼ 配列 ▼▼▼");
	
	array();
	vector();
	map();

	println!("▲▲▲ 配列 ▲▲▲");
    println!("");
}

fn array() {
	// [型; サイズ] = [値, 値, 値...]
    let nums: [i32; 3] = [10, 20, 30];

    println!("最初の数字: {}", nums[0]); // 0番目を取得
    
    // nums.push(40); // 👈 エラー！ サイズは変えられません
}

fn vector() {
	// mut をつけて書き換え可能にする
    let mut names = vec!["Google", "Amazon"];

    // 追加する (push)
    names.push("Facebook");
    
    println!("現在のリスト: {:?}", names); // {:?} は配列の中身を綺麗に出すデバッグ表示

    // 順番に取り出す
    for name in &names {
        println!("サイト名: {}", name);
    }
}

fn map() {
	let mut cache = HashMap::new();

    // データを保存 (insert)
    // キー: URL, 値: ページの内容
    cache.insert("https://example.com", "<html>Hello</html>");
    cache.insert("https://google.com", "<html>Search</html>");

    // データを取り出す (get)
    let url = "https://example.com";
    
    // getの結果は少し特殊です（後述）
    match cache.get(url) {
        Some(content) => println!("キャッシュヒット！中身: {}", content),
        None => println!("キャッシュにありませんでした"),
    }
}
