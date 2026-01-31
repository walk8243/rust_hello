pub fn main() {
	println!("▼▼▼ 分岐 ▼▼▼");

    let status_code = 404;

    if status_code == 200 {
        println!("成功です！");
    } else if status_code == 404 {
        println!("見つかりません...");
    } else {
        println!("その他のエラー");
    }

	match status_code {
        200 => println!("OK"),
        404 => println!("Not Found"),
        500 => println!("Internal Server Error"),
        _ => println!("知らないステータスコードです"), // _ は「その他すべて」
    }

    println!("▲▲▲ 分岐 ▲▲▲");
    println!("");
}
