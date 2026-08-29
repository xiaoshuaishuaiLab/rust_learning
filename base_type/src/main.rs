use num::Complex;

fn main() {
    /*// 断言0.1 + 0.2与0.3相等 false
        assert!(0.1 + 0.2 == 0.3); // assertion failed: 0.1 + 0.2 == 0.3
    */

    /* let abc: (f32, f32, f32) = (0.1, 0.2, 0.3);
    let xyz: (f64, f64, f64) = (0.1, 0.2, 0.3);

    println!("abc (f32)");
    println!("   0.1 + 0.2: {:x}", (abc.0 + abc.1).to_bits());
    println!("         0.3: {:x}", (abc.2).to_bits());
    println!();

    println!("xyz (f64)");
    println!("   0.1 + 0.2: {:x}", (xyz.0 + xyz.1).to_bits());
    println!("         0.3: {:x}", (xyz.2).to_bits());
    println!();

    assert!(abc.0 + abc.1 == abc.2);
    assert!(xyz.0 + xyz.1 == xyz.2);*/

    /* // 加法
    let sum = 5 + 10;

    // 减法
    let difference = 95.5 - 4.3;

    // 乘法
    let product = 4 * 30;

    // 除法
    let quotient = 56.7 / 32.2;

    // 求余
    let remainder = 43 % 5;*/

    /* // 编译器会进行自动推导，给予twenty i32的类型
    let twenty = 20;
    // 类型标注
    let twenty_one: i32 = 21;
    // 通过类型后缀的方式进行类型标注：22是i32类型
    let twenty_two = 22i32;

    // 只有同样类型，才能运算
    let addition = twenty + twenty_one + twenty_two;
    println!("{} + {} + {} = {}", twenty, twenty_one, twenty_two, addition);

    // 对于较长的数字，可以用_进行分割，提升可读性
    let one_million: i64 = 1_000_000;
    println!("{}", one_million.pow(2));

    // 定义一个f32数组，其中42.0会自动被推导为f32类型
    let forty_twos = [
            42.0,
            42f32,
            42.0_f32,
    ];

    // 打印数组中第一个值，并控制小数位为2位
    println!("{:.2}", forty_twos[0]);
    */

  /*  for i in 1..=5 {
        println!("{}", i);
    }
*/
  /*  for i in 'a'..='z' {
        println!("{}", i);
    }*/


    /*let a = Complex { re: 2.1, im: -1.2 };
    let b = Complex::new(11.1, 22.2);
    let result = a + b;

    println!("{} + {}i", result.re, result.im)

    这段代码展示了 **Rust 语言**中使用自定义复数结构体进行运算符重载和加法操作的示例。下面逐行解释：

    ---

    ## 1. 创建第一个复数 `a`
    ```rust
    let a = Complex { re: 2.1, im: -1.2 };
    ```
    - 使用**结构体字段初始化语法**创建 `Complex` 实例
        - `re`（实部）设为 `2.1`
    - `im`（虚部）设为 `-1.2`

    ---

    ## 2. 创建第二个复数 `b`
    ```rust
    let b = Complex::new(11.1, 22.2);
    ```
    - 使用 `Complex` 结构体的**关联函数**（类似静态方法）`new` 创建实例
        - 实部 `11.1`，虚部 `22.2`

    ---

    ## 3. 加法运算
    ```rust
    let result = a + b;
    ```
    - 这里使用了 `+` 运算符
    - 说明 `Complex` 结构体**实现了 `std::ops::Add` trait**，重载了加法操作
    - 实际上会调用类似 `add(self, other) -> Self` 的方法，将两个复数的实部和虚部分别相加

    ---

    ## 4. 打印结果
    ```rust
    println!("{} + {}i", result.re, result.im)
    ```
    - 格式化输出：`实部 + 虚部i`
    - 结果为 `13.2 + 21i`（因为 `2.1+11.1=13.2`，`-1.2+22.2=21.0`）

    ---

    ## 完整代码通常还需要定义结构体和实现 Add
    实际完整代码可能类似：

    ```rust
    use std::ops::Add;

    #[derive(Debug)]
    struct Complex {
    re: f64,
    im: f64,
    }

    impl Complex {
    fn new(re: f64, im: f64) -> Self {
    Complex { re, im }
    }
    }

    impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
    Complex {
    re: self.re + other.re,
    im: self.im + other.im,
    }
    }
    }
    ```

    ---

    ## 关键知识点
    | 概念 | 说明 |
    |------|------|
    | **结构体** | 自定义数据类型，包含 `re` 和 `im` 字段 |
    | **关联函数** | `Complex::new` 类似构造函数 |
    | **Trait 重载** | 实现 `Add` trait 让 `+` 运算符可用 |
    | **不可变性** | 默认变量不可变，但这里没有修改，只是读取 |
    | **所有权** | `a + b` 会消耗 `a` 和 `b` 的所有权（如果 Add 实现为 `self` 而非 `&self`） |

    ---

    ## 输出结果
    13.2 + 21i*/

}
