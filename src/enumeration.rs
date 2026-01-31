pub fn main() {
    println!("▼▼▼ 分岐 ▼▼▼");

    basic();
    super_power();

    println!("▲▲▲ 分岐 ▲▲▲");
}

// IPアドレスの種類を表す
enum IpAddrKind {
    V4,
    V6,
}
fn basic() {
    let four = IpAddrKind::V4;

    match four {
        IpAddrKind::V4 => println!("IPv4アドレスです"),
        IpAddrKind::V6 => println!("IPv6アドレスです"),
    }
}

enum WebEvent {
    // データなし
    PageLoad,
    // 文字列を持つ
    Click(String), // 例: "LoginButton"
    // 座標(x, y)を持つ
    Scroll(i64, i64), // 例: (0, 500)
    // 3つの数字を持つ（RGB色など）
    KeyPress(char), // 例: 'c'
}
fn super_power() {
    // クリックイベントを作る
    let event = WebEvent::Click(String::from("送信ボタン"));

    // matchで中身を取り出す
    match event {
        WebEvent::PageLoad => println!("ページ読み込み"),
        WebEvent::Click(button_name) => println!("{} が押されました", button_name),
        WebEvent::Scroll(x, y) => println!("スクロール位置: {}, {}", x, y),
        WebEvent::KeyPress(c) => println!("キー入力: {}", c),
    }
}
