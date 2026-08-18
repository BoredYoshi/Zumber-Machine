#![feature(variant_count)]
#![feature(float_gamma)]
#![feature(wrapping_int_impl)]
#![feature(slice_concat_trait)]

use std::borrow::Borrow;
use std::fmt::{Display};
use std::fs;
use std::num::Wrapping;
use std::slice::Join;
use strum::{EnumIter, IntoEnumIterator};
use zstd::stream::zio::Writer;

fn main() {
    println!("{}", !2i32);

    let mut t: Tree<Zumber> = announce_einheit();
    let mut char_target: usize = 1;
    let max_char: usize = 19+1;
    let ops = Operation::summon_sorted_operations();
    let mut ops_temp;
    let mut temp_vec: Vec<Zumber> = Vec::new();

    while char_target < max_char {
        for zum in &t.i_sorted_nodes {
            ops_temp = ops.iter().filter(|o| o.len() <= char_target - zum.length);
            for op in ops_temp {
                if op.is_binary() {
                    for zum2 in Tree::<Zumber>::select_zumbers(&t, char_target - zum.length - op.len(), op.prec()) {
                        if (char_target == zum.length + op.len() + zum2.length) {
                            let z = Zumber::operate(
                                *op,
                                *(&t.i_sorted_nodes.iter().position(|z| z.value == zum.value && z.operation.prec() == zum.operation.prec()).expect("Binary Fail 1")),
                                Some(*(&t.i_sorted_nodes.iter().position(|z| z.value == zum2.value && z.operation.prec() == zum2.operation.prec()).expect("Binary Fail 2"))),
                                &t
                            );

                            if z.is_some() {
                                let z2 = &z.unwrap();
                                if Tree::<Zumber>::check_number(&t, z2) && check_against(&z2, &temp_vec) && z2.value.is_finite() {
                                    temp_vec.push(z2.clone());
                                }
                            }
                        }
                    }
                } else {
                    if (char_target == zum.length + op.len()) {
                        let z = Zumber::operate(
                            *op,
                            *(&t.i_sorted_nodes.iter().position(|z| z.value == zum.value && z.operation.prec() == zum.operation.prec())
                                .expect("Unary Fail")),
                            None,
                            &t
                        );

                        if z.is_some() {
                            let z2 = &z.unwrap();
                            if Tree::<Zumber>::check_number(&t, z2) && check_against(&z2, &temp_vec) && z2.value.is_finite() {
                                temp_vec.push(z2.clone());
                            }
                        }
                    }
                }
            }
        }

        fs::write(
            (char_target.to_string()+"_counting.txt"),
            display_tree(temp_vec.iter().collect(), &t)
        ).expect("PANIC FOR VERY GOOD REASON");

        t.i_sorted_nodes.append(&mut temp_vec);
        temp_vec = Vec::new();
        char_target += 1;
    }


    println!("\n\n\n\n Integers:");
    let ints: Tree<&Zumber> = Tree {i_sorted_nodes: t.i_sorted_nodes.iter().filter(|a| i32(a.value).is_some() && 0f64 < a.value && a.value < 200f64).collect()};

    let mut new_ints = ints.i_sorted_nodes.clone();
    new_ints.sort_by(|a, b| a.value.total_cmp(&b.value).then(a.length.cmp(&b.length)));
    fs::write(
        "counting.txt",
        display_tree(new_ints, &t)
    ).expect("TODO: panic message");
}

fn check_against(zum: &Zumber, vec: &Vec<Zumber>) -> bool {
    vec.iter().filter(|a| (a.value*10000000f64).round() == (zum.value*10000000f64).round()).filter(|b| b.length <= zum.length).filter(|c| c.operation.prec() <= zum.operation.prec() || c.length < zum.length - 2).peekable().peek().is_none()
}

fn display_tree(vec: Vec<&Zumber>, t: &Tree<Zumber>) -> String {
    let mut tree: String = String::new();
    vec.iter().for_each( |z|
        tree.push_str(format!("{} | {} \n", z.write_operation(t).as_str(), z.get_display()).as_str())
    );
    tree
}

#[derive(EnumIter, Copy, Clone, Debug)]
enum Operation {
    Grouping(),
    Cube(),
    Sqrt(),
    Cbrt(),
    Fix(),
    Ceil(),
    Factorial(),
    Exponentiation(),
    Einheit(),
    UnaryMinus(),
    BitwiseNot(),
    UnaryPercentage(),
    ImplicitMultiplication(),
    Multiply(),
    Divide(),
    Modulo(),
    Add(),
    Subtract(),
    BitShiftLeft(),
    BitShiftRight(),
    LogicShiftRight(),
    BitAnd(),
    BitXor(),
    BitOr(),
}

struct Tree<T> {
    i_sorted_nodes: Vec<T>
}

#[derive(Clone)]
struct Zumber {
    value: f64,
    operation: Operation,
    length: usize,
    vec: Vec<usize>,
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl<T> Tree<T> {
    fn check_number(this: &Tree<Zumber>, z: &Zumber) -> bool {
        check_against(z, &this.i_sorted_nodes)
    }
}

impl Tree<Zumber> {
    fn select_zumbers(&self, len: usize, prec: i8) -> Vec<&Zumber> {
        self.i_sorted_nodes.iter().filter(|o| o.length <= len && (o.operation.prec() <= prec || o.operation.prec() == 0 || o.operation.prec() == 1 || (o.operation.prec() == 5 && prec == 4) )).collect::<Vec<&Zumber>>()
    }
}

impl Tree<Zumber> {
    fn display_tree(&self) -> String {
        let mut tree: String = String::new();
        self.i_sorted_nodes.iter().for_each( |z|
            tree.push_str(format!("{} | {}", z.write_operation(self).as_str(), z.get_display()).as_str())
        );
        tree
    }
}

impl Tree<Zumber> {
    fn new_zumber_tree() -> Self {
        let mut tree = Tree {i_sorted_nodes: vec!(Zumber::zero())};
        tree
    }
}

impl<'a> Operation {
    fn is_binary(&self) -> bool {
        match *self {
            Operation::Einheit() => false,
            Operation::Grouping() => false,
            Operation::Cube() => false,
            Operation::Sqrt() => false,
            Operation::Cbrt() => false,
            Operation::Fix() => false,
            Operation::Ceil() => false,
            Operation::Factorial() => false,
            Operation::Exponentiation() => true,
            Operation::UnaryMinus() => false,
            Operation::BitwiseNot() => false,
            Operation::UnaryPercentage() => false,
            Operation::ImplicitMultiplication() => true,
            Operation::Multiply() => true,
            Operation::Divide() => true,
            Operation::Modulo() => true,
            Operation::Add() => true,
            Operation::Subtract() => true,
            Operation::BitShiftLeft() => true,
            Operation::BitShiftRight() => true,
            Operation::LogicShiftRight() => true,
            Operation::BitAnd() => true,
            Operation::BitXor() => true,
            Operation::BitOr() => true,
        }
    }

    fn len(&self) -> usize {
        match *self {
            Operation::Einheit() => 0,
            Operation::Grouping() => 2,
            Operation::Cube() => 6,
            Operation::Sqrt() => 6,
            Operation::Cbrt() => 6,
            Operation::Fix() => 5,
            Operation::Ceil() => 6,
            Operation::Factorial() => 1,
            Operation::Exponentiation() => 1,
            Operation::UnaryMinus() => 1,
            Operation::BitwiseNot() => 1,
            Operation::UnaryPercentage() => 1,
            Operation::ImplicitMultiplication() => 0,
            Operation::Multiply() => 1,
            Operation::Divide() => 1,
            Operation::Modulo() => 1,
            Operation::Add() => 1,
            Operation::Subtract() => 1,
            Operation::BitShiftLeft() => 2,
            Operation::BitShiftRight() => 2,
            Operation::LogicShiftRight() => 3,
            Operation::BitAnd() => 1,
            Operation::BitXor() => 2,
            Operation::BitOr() => 1
        }
    }

    /// # Precendence Values
    /// () [] {}       - 0
    /// x() x[] x.y :  - 1
    /// '              - 2
    /// !              - 3
    /// ^ .^           - 4
    /// UNARY + - ~    - 5
    /// UNARY %        - 6
    /// ()()           - 7
    /// * / .* ./ %    - 8
    /// + -            - 9
    /// :              - 10
    /// << >> >>>      - 11
    /// &              - 12
    /// ^|             - 13
    /// |              - 14
    /// ,              - 15
    /// ;              - 16
    ///
    fn prec(&self) -> i8 {
        match *self {
            Operation::Einheit() => -1,
            Operation::Grouping() => 0,
            Operation::Cube() => 1,
            Operation::Sqrt() => 1,
            Operation::Cbrt() => 1,
            Operation::Fix() => 1,
            Operation::Ceil() => 1,
            Operation::Factorial() => 3,
            Operation::Exponentiation() => 4,
            Operation::UnaryMinus() => 5,
            Operation::BitwiseNot() => 5,
            Operation::UnaryPercentage() => 6,
            Operation::ImplicitMultiplication() => 7,
            Operation::Multiply() => 8,
            Operation::Divide() => 8,
            Operation::Modulo() => 8,
            Operation::Add() => 9,
            Operation::Subtract() => 9,
            Operation::BitShiftLeft() => 11,
            Operation::BitShiftRight() => 11,
            Operation::LogicShiftRight() => 11,
            Operation::BitAnd() => 12,
            Operation::BitXor() => 13,
            Operation::BitOr() => 14,
        }
    }

    fn summon_sorted_operations() -> [Operation;std::mem::variant_count::<Operation>()-1] {
        let mut i: usize = 0;
        let mut lengths: [crate::Operation;std::mem::variant_count::<Operation>()-1] = [Self::Einheit();std::mem::variant_count::<Operation>()-1];
        for oper in Operation::iter() {
            if (oper.prec() != -1) {
                lengths[i] = oper;
                i += 1;
            }
        }
        lengths.sort_by(|a,b| a.len().cmp(&b.len()));
        lengths
    }
}

fn i32(value: f64) -> Option<i32> {
    if value.round() == value && value.is_finite() {Some(value as i32)} else {None}
}

fn fix(value: f64) -> f64 {
    if value < 0f64 {value.ceil()} else {value.floor()}
}

fn create_display(z: &Zumber) -> String{

    let vec_0: String; if z.vec.get(0).is_some() {vec_0 = z.vec.get(0).expect("lies").to_string()} else {vec_0 = "".to_string()}
    let vec_1; if z.vec.get(1).is_some() {vec_1 = ", ".to_string()+z.vec.get(1).expect("lies").to_string().as_str()} else {vec_1 = "".to_string()}
    z.value.to_string()+" : [len: "+z.length.to_string().as_str()+", oper: "+z.operation.to_string().as_str()+"] ["+vec_0.as_str()+vec_1.as_str()+"]"
}

impl Zumber {
    fn write_operation(&self, tree: &Tree<Zumber>) -> String {
        let s1: String;
        let s2: String;
        if self.vec.get(0).is_some() {
            s1 = tree.i_sorted_nodes.get(*self.vec.get(0).unwrap()).unwrap().write_operation(tree);
        } else { s1 = "".to_string();}
        if self.vec.get(1).is_some() {
            s2 = tree.i_sorted_nodes.get(*self.vec.get(1).unwrap()).unwrap().write_operation(tree);
        } else { s2 = "".to_string();}
        match self.operation {
            Operation::Einheit() => "0".to_string(),
            Operation::Grouping() => format!("({})",s1),
            Operation::Cube() => format!("cube({})",s1),
            Operation::Sqrt() => format!("sqrt({})",s1),
            Operation::Cbrt() => format!("cbrt({})",s1),
            Operation::Fix() => format!("fix({})",s1),
            Operation::Ceil() => format!("ceil({})",s1),
            Operation::Factorial() => format!("{}!",s1),
            Operation::Exponentiation() => format!("{}^{}",s1,s2),
            Operation::BitwiseNot() => format!("~{}",s1),
            Operation::UnaryMinus() => format!("-{}",s1),
            Operation::UnaryPercentage() => format!("{}%",s1),
            Operation::ImplicitMultiplication() => format!("{}{}",s1,s2),
            Operation::Multiply() => format!("{}*{}",s1,s2),
            Operation::Divide() => format!("{}/{}",s1,s2),
            Operation::Modulo() => format!("{}%{}",s1,s2),
            Operation::Add() => format!("{}+{}",s1,s2),
            Operation::Subtract() => format!("{}-{}",s1,s2),
            Operation::BitShiftLeft() => format!("{}<<{}",s1,s2),
            Operation::BitShiftRight() => format!("{}>>{}",s1,s2),
            Operation::LogicShiftRight() => format!("{}>>>{}",s1,s2),
            Operation::BitAnd() => format!("{}&{}",s1,s2),
            Operation::BitXor() => format!("{}^|{}",s1,s2),
            Operation::BitOr() => format!("{}|{}",s1,s2),
        }
    }

    fn get_display(&self) -> String {
        create_display(self)
    }

    fn zero() -> Zumber {
        Zumber { value: 0f64, operation: Operation::Einheit(), length: 1, vec: Vec::new()}
    }

    fn percentage_test(zumber: &Zumber, tree: &Tree<Zumber>) -> bool {
        zumber.vec.get(0).is_some() && tree.i_sorted_nodes.get(*zumber.vec.get(0).unwrap()).unwrap().vec.get(1).is_some_and(|u| tree.i_sorted_nodes.get(*u).is_some_and(|z| z.operation.prec() == 6)) && Self::percentage_test(&tree.i_sorted_nodes.get(*zumber.vec.get(0).unwrap()).unwrap().clone(), tree)
    }

    fn operate(operation: Operation, val1_id: usize, val2_id: Option<usize>, tree: &Tree<Zumber>) -> Option<Zumber> {

        let mut ret = match operation {
            Operation::Einheit() => {return None}
            Operation::Grouping() => {let z1 = &tree.i_sorted_nodes[val1_id]; let mut z = Zumber {value: z1.value, operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                 z
            }
            Operation::Cube() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.powi(3)), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Sqrt() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.sqrt()), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Cbrt() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.cbrt()), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Fix() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: fix(z1.value), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Ceil() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.ceil()), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Factorial() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 3 {return None}
                let mut z = Zumber {value: (z1.value+1f64).gamma(), operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::Exponentiation() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 4 {return None}
                if z2.operation.prec() == 4 || z2.operation.prec() > 5 {return None}
                let mut z = Zumber {value: (z1.value).powf(z2.value), operation, length: z1.length + z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::UnaryMinus() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: -z1.value, operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::BitwiseNot() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: f64::from(!i32(z1.value)?), operation, length: tree.i_sorted_nodes[val1_id].length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::UnaryPercentage() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: z1.value/100f64, operation, length: z1.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z
            }
            Operation::ImplicitMultiplication() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() == 6 || z1.operation.prec() > 7 || Self::percentage_test(z1, tree) {return None}
                if z2.operation.prec() > 7 {return None}
                if !(z1.operation.prec() == 0 || z1.operation.prec() == 3 || z2.operation.prec() == 0) {return None}
                let mut z = Zumber {value: z1.value*z2.value, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Multiply() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value*z2.value, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Divide() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value/z2.value, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Modulo() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value%z2.value, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Add() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 9 || z1.operation.prec() == 6 || Self::percentage_test(z1, tree) {return None}
                if z2.operation.prec() > 8 {return None}
                let z3 = if z2.operation.prec() == 6 { z1.value*(z2.value/100f64) } else {z2.value};
                let mut z = Zumber {value: z1.value+z3, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Subtract() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 9 || z1.operation.prec() == 6 || Self::percentage_test(z1, tree) {return None}
                if z2.operation.prec() > 8 {return None}
                let z3 = if z2.operation.prec() == 6 { z1.value*(z2.value/100f64) } else {z2.value};
                let mut z = Zumber {value: z1.value-z3, operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitShiftLeft() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                if z1.value > 4294967295f64 {return None}
                let mut z = Zumber {value: f64::from(Wrapping(i32(z1.value)?).rotate_left(i32(z2.value)? as u32).0), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitShiftRight() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                if z1.value > 4294967295f64 {return None}
                let mut z = Zumber {value: f64::from(Wrapping(i32(z1.value)?).rotate_right(i32(z2.value)? as u32).0), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::LogicShiftRight() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                let mut z = Zumber {value: f64::from(Wrapping(u32::from_be_bytes(i32(z1.value)?.to_be_bytes())).rotate_right(i32(z2.value)? as u32).0), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitAnd() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 12 {return None}
                if z2.operation.prec() > 11 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?&i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitXor() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 13 {return None}
                if z2.operation.prec() > 12 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?^i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitOr() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 14 {return None}
                if z2.operation.prec() > 13 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?|i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new()};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
        };
        ret.length += operation.len();
        Some(ret)
    }
}
fn announce_einheit<'a>() -> Tree<Zumber> {
    println!("Preparing to Announce");
    let mut tree: Tree<Zumber> = Tree::new_zumber_tree();
    println!("EINHEIT!");
    tree
}