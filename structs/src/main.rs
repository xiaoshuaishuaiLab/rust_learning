use std::mem::needs_drop;

fn main() {
    // let mut user1 = User {
    //     active: true,
    //     username: String::from("someusername123"),
    //     email: String::from("someone@example.com"),
    //     sign_in_count: 1,
    // };
    //
    // println!("{}", user1.email);
    // user1.email = String::from("anotheremail@example.com");
    // println!("{}", user1.email);
    //
    // let user2 = build_user(String::from("shuai"), String::from("11@qq.com"));
    // println!("{},{}", user2.username,user2.email);
    //
    // let color = Color(255, 255, 255);
    // println!("{},{}", color.0, color.1);
    //
    // let alwaysEqual = AlwaysEqual;

    let rect1 = (30, 50);

    println!(
        "The area of the rectangle is {} square pixels.",
        area(rect1)
    );

}
fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

struct AlwaysEqual;

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// struct User2 {
//     active: bool,
//     username: &str,
//     email: &str,
//     sign_in_count: u64,
// }

struct Color(i32, i32, i32);
