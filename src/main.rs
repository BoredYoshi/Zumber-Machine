#![feature(variant_count)]
#![feature(float_gamma)]
#![feature(wrapping_int_impl)]
#![feature(slice_concat_trait)]
#![feature(core_float_math)]
#![feature(float_erf)]
extern crate core;

use core::f64::math::sqrt;
use std::collections::HashMap;
use std::f64::consts::E;
use std::fmt::{Display};
use std::fs;
use std::fs::File;
use std::io::Write;
use std::num::Wrapping;
use std::ops::{BitAnd, Rem, RemAssign};
use dahl_bellnumber::bell;
use strum::{EnumIter, IntoEnumIterator};
use spfunc::zeta::zeta;

fn main() {
    let mut t: Tree<Zumber> = announce_einheit();
    let mut char_target: usize = 1;
    let max_char: usize = 24+1;
    let ops = Operation::summon_sorted_operations();
    let mut ops_temp;

    println!("{}", (40f64).rem_euclid(-1f64));


    t.index_changes.push(0);

    if !fs::exists("output").unwrap() {
        fs::create_dir(
            "output"
        ).expect("PANIC FOR A VERY BAD REASON");
    }


    while char_target < max_char {
        let mut temp_vec: Vec<Option<Zumber>> = Vec::new();
        let mut temp_hash: HashMap<Zumber, Vec<usize>> = HashMap::new();
        let mut i = 0;
        println!("beginning new set with target {}, tree size: {} \n", char_target, size_of::<Zumber>() * t.i_sorted_nodes.len() );
        for zum in &t.i_sorted_nodes {
            //print!("{} ", zum.value);
            ops_temp = ops.iter().filter(|o| o.len() <= char_target - zum.length);
            for op in ops_temp {
                if op.is_binary() && zum.length + op.len() != char_target {
                    //if char_target == 19 {
                        //print!("{} ", temp_hash.capacity());
                    //}
                    let sel_zum_low= *t.index_changes.get(char_target-(op.len()+zum.length)).unwrap();
                    let sel_zum_high;

                    if char_target-(op.len()+zum.length) == t.index_changes.len() - 1 {
                        sel_zum_high = t.i_sorted_nodes.last().unwrap().position;
                    } else {
                        sel_zum_high = *t.index_changes.get(char_target-(op.len()+zum.length)+1).unwrap();
                    }

                    /*if (char_target == 7) {
                        println!("l: {}", zum.value);
                        println!("h: {}\n_", op.prec());
                    }*/

                    for zum2 in &t.i_sorted_nodes[sel_zum_low..sel_zum_high] {
                        //if char_target == 19 {
                            //print!("{} ", temp_vec.capacity());
                            //std::io::stdout().flush().unwrap();

                            /*if zum.value == 4294967295f64 {
                                print!("e");
                            }*/
                        //}
                        if zum2.operation.prec() < op.prec() || (zum2.operation.prec() <= 5 && op.prec() == 4 ) {
                            let z = Zumber::operate(
                                *op,
                                zum.position,
                                Some(zum2.position),
                                &t
                            );

                            if z.is_some() {
                                let z2 = z.unwrap();
                                //print!("[{}] ", z2.value);
                                if z2.value.is_finite() && z2.value.abs() > 0.00000001f64 && z2.value.abs() < 1e40 && Tree::<Zumber>::check_number(&t, &z2) && check_against_temp_vec(&z2, &mut temp_vec, &temp_hash) {
                                    let mut temp;
                                    if temp_hash.contains_key(&z2) {
                                        temp = temp_hash.get(&z2).unwrap().clone();
                                    } else {
                                        temp = vec!(i)
                                    }
                                    temp.push(i);
                                    temp_vec.push(Some(z2.clone()));
                                    temp_hash.insert(z2, temp);

                                    i+=1;
                                }
                            }
                        }
                    }
                } else if char_target == zum.length + op.len() {
                    let z = Zumber::operate(
                        *op,
                        zum.position,
                        None,
                        &t
                    );

                    if z.is_some() {
                        let z2 = z.unwrap();
                        //print!("[{}] ", z2.value);
                        if z2.value.is_finite() && z2.value.abs() > 0.00000001f64 && z2.value.abs() < 1e40 && Tree::<Zumber>::check_number(&t, &z2) && check_against_temp_vec(&z2, &mut temp_vec, &temp_hash) {
                            let mut temp;
                            if temp_hash.contains_key(&z2) {
                                temp = temp_hash.get(&z2).unwrap().clone();
                            } else {
                                temp = vec!(i)
                            }
                            temp.push(i);
                            temp_vec.push(Some(z2.clone()));
                            temp_hash.insert(z2, temp);

                            i+=1;
                        }
                    }
                }
            }
        }

        println!("finishing up...");

        i = 0;


        temp_vec.iter().flat_map(|a| a.iter()).for_each(|z| {
            t.i_sorted_nodes.push(z.clone())
        });

        temp_vec.iter_mut().for_each(|z| {
            if z.is_some() {
                i += 1;
                let temp_z = t.i_sorted_nodes.get_mut(z.clone().unwrap().position + i).unwrap();
                temp_z.position += i;
                if t.zum_hash.contains_key(temp_z) {
                    t.zum_hash.get_mut(temp_z).unwrap().push(temp_z.position);
                } else {
                    t.zum_hash.insert(temp_z.clone(), vec!(temp_z.position));
                }
            }

        });

        if temp_vec.last().is_some() {t.index_changes.push(temp_vec.last().unwrap().as_ref().unwrap().position + 1);} else {t.index_changes.push(0);}

        println!("transfer complete");

        //display_tree(temp_vec.iter().flat_map(|a| a.iter()).collect(), &t, &mut File::create(format!("./output/{}_counting.txt",char_target)).unwrap());

        //println!("floats");

        display_tree(temp_vec.iter().flat_map(|a| a.iter()).filter(|a| (a.value - a.value.round()).abs() < 0.00000001f64 && 0f64 < a.value && a.value < 10000f64).collect(), &t, &mut File::create(format!("./output/{}_counting_int.txt", char_target)).unwrap());

        println!("ints");

        drop(temp_vec);
        drop(temp_hash);

        char_target += 1;
    }


    println!("\n\n\n\n Integers:");
    let ints: Tree<&Zumber> = Tree {i_sorted_nodes: t.i_sorted_nodes.iter().filter(|a| (a.value - a.value.round()).abs() < 0.00000001f64 && 0f64 < a.value && a.value < 10000f64).collect(), index_changes: Vec::new(), zum_hash: HashMap::new() };

    let mut new_ints = ints.i_sorted_nodes.clone();
    new_ints.sort_by(|a, b| a.value.total_cmp(&b.value).then(a.length.cmp(&b.length)));
    let mut i = 0;

    let mut final_ints = Vec::new();
    new_ints.iter().for_each(|x| {
        if t.zum_hash.contains_key(x) {
            if final_ints.last().is_none_or(|f| f != x) {
                final_ints.push(t.i_sorted_nodes.get(*t.zum_hash.get(*x).unwrap().first().unwrap()).clone().unwrap());
            }
        }
    });
    display_tree(final_ints, &t, &mut File::create("./output/counting.txt").unwrap());
}

fn check_against_temp_vec(zum: &Zumber, vec: &mut Vec<Option<Zumber>>, hash: &HashMap<Zumber, Vec<usize>>) -> bool {
    if hash.contains_key(&zum) {
        let mut check: bool = true;
        for i in hash.get(&zum).unwrap() {
            let z = vec.get(*i).unwrap();
            if z.is_some() && !(z.clone().unwrap().operation.prec() > zum.operation.prec()) {
                check = false;
                break;
            } else {
                vec[*i] = None;
            }
        }
        check
    } else {
        true
    }
}

fn check_against(zum: &Zumber, vec: &Vec<Zumber>, hash: &HashMap<Zumber, Vec<usize>>) -> bool {
    if hash.contains_key(&zum) {
        let mut check: bool = true;
        for i in hash.get(zum).unwrap() {
            let z = vec.get(*i).unwrap();
            if !((z.length + 1 >= zum.length && z.operation.prec() > zum.operation.prec()) || (z.length == zum.length - 2 && zum.operation.prec() < 3)) {
                check = false;
                break;
            }
        }
        check
    } else {
        true
    }
}

fn display_tree(vec: Vec<&Zumber>, t: &Tree<Zumber>, output: &mut File) {
    let mut tree: String = String::new();
    vec.iter().for_each( |z| {
        tree.push_str(format!("{} | {} \n", z.write_operation(t).as_str(), z.get_display()).as_str());

        if tree.len() > 5000 {
            output.write_all(tree.as_bytes());
            tree.clear();
        }
    });
    output.write_all(tree.as_bytes());
    tree.clear();
}

fn catalan(n: f64) -> f64 {
    (2f64*n+1f64).gamma()/((n+2f64).gamma()*(n+1f64).gamma())
}

fn bell_number(n: i32) -> Option<i32> {
    if n <= 1000000000 && i32::try_from(bell(n as usize)).is_ok() {Some(i32::try_from(bell(n as usize)).unwrap())} else {None}
}

fn binomial_coefficient(n: f64, k: f64) -> f64 {
    (n+1f64).gamma()/((k+1f64).gamma()*((n-k+1f64).gamma()))
}

fn composition(n: f64, k: f64) -> f64 {
    binomial_coefficient(n-1f64, k-1f64)
}


#[derive(EnumIter, Copy, Clone, Debug)]
enum Operation {
    Grouping(),
    Cube(),
    Sqrt(),
    Cbrt(),
    Fix(),
    Ceil(),
    Hypot(),
    Log(),
    BellNumbers(),
    Catalan(),
    Composition(),
    Combinations(),
    LGamma(),
    Erf(),
    Zeta(),
    ACos(),
    ACosh(),
    ASin(),
    ASinh(),
    ATan(),
    ATanh(),
    Cos(),
    Cosh(),
    Cot(),
    Coth(),
    Csc(),
    Csch(),
    Sec(),
    Sech(),
    Sin(),
    Sinh(),
    Tan(),
    Tanh(),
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
    i_sorted_nodes: Vec<T>,
    index_changes: Vec<usize>,
    zum_hash: HashMap<Zumber, Vec<usize>>,
}

#[derive(Clone)]
struct Zumber {
    value: f64,
    operation: Operation,
    length: usize,
    vec: Vec<usize>,
    position: usize,
    ends_with_percent: bool,
    allows_implicit_mult: bool,
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl<T> Tree<T> {
    fn check_number(this: &Tree<Zumber>, z: &Zumber) -> bool {
        check_against(z, &this.i_sorted_nodes, &this.zum_hash)
    }
}

impl Tree<Zumber> {
    fn new_zumber_tree() -> Self {
        let mut tree = Tree {i_sorted_nodes: vec!(Zumber::zero()), index_changes: Vec::new(), zum_hash : HashMap::new() };
        tree.zum_hash.insert(tree.i_sorted_nodes.last().unwrap().clone(), vec!(tree.i_sorted_nodes.last().unwrap().position));
        tree
    }
}

impl Operation {
    fn is_binary(&self) -> bool {
        match *self {
            Operation::Einheit() => false,
            Operation::Grouping() => false,
            Operation::Cube() => false,
            Operation::Sqrt() => false,
            Operation::Cbrt() => false,
            Operation::Fix() => false,
            Operation::Ceil() => false,
            Operation::Hypot() => true,
            Operation::Log() => false,
            Operation::BellNumbers() => false,
            Operation::Catalan() => false,
            Operation::Composition() => true,
            Operation::Combinations() => true,
            Operation::LGamma() => false,
            Operation::Erf() => false,
            Operation::Zeta() => false,
            Operation::ACos() => false,
            Operation::ACosh() => false,
            Operation::ASin() => false,
            Operation::ASinh() => false,
            Operation::ATan() => false,
            Operation::ATanh() => false,
            Operation::Cos() => false,
            Operation::Cosh() => false,
            Operation::Cot() => false,
            Operation::Coth() => false,
            Operation::Csc() => false,
            Operation::Csch() => false,
            Operation::Sec() => false,
            Operation::Sech() => false,
            Operation::Sin() => false,
            Operation::Sinh() => false,
            Operation::Tan() => false,
            Operation::Tanh() => false,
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
            Operation::Hypot() => 8,
            Operation::Log() => 5,
            Operation::BellNumbers() => 13,
            Operation::Catalan() => 9,
            Operation::Composition() => 14,
            Operation::Combinations() => 15,
            Operation::LGamma() => 8,
            Operation::Erf() => 5,
            Operation::Zeta() => 6,
            Operation::ACos() => 6,
            Operation::ACosh() => 7,
            Operation::ASin() => 6,
            Operation::ASinh() => 7,
            Operation::ATan() => 6,
            Operation::ATanh() => 7,
            Operation::Cos() => 5,
            Operation::Cosh() => 6,
            Operation::Cot() => 5,
            Operation::Coth() => 6,
            Operation::Csc() => 5,
            Operation::Csch() => 6,
            Operation::Sec() => 5,
            Operation::Sech() => 6,
            Operation::Sin() => 5,
            Operation::Sinh() => 6,
            Operation::Tan() => 5,
            Operation::Tanh() => 6,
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
            Operation::Hypot() => 1,
            Operation::Log() => 1,
            Operation::BellNumbers() => 1,
            Operation::Catalan() => 1,
            Operation::Composition() => 1,
            Operation::Combinations() => 1,
            Operation::LGamma() => 1,
            Operation::Erf() => 1,
            Operation::Zeta() => 1,
            Operation::ACos() => 1,
            Operation::ACosh() => 1,
            Operation::ASin() => 1,
            Operation::ASinh() => 1,
            Operation::ATan() => 1,
            Operation::ATanh() => 1,
            Operation::Cos() => 1,
            Operation::Cosh() => 1,
            Operation::Cot() => 1,
            Operation::Coth() => 1,
            Operation::Csc() => 1,
            Operation::Csch() => 1,
            Operation::Sec() => 1,
            Operation::Sech() => 1,
            Operation::Sin() => 1,
            Operation::Sinh() => 1,
            Operation::Tan() => 1,
            Operation::Tanh() => 1,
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
    if value == value.trunc() {Some(value as i32)} else {None}
}

fn fix(value: f64) -> f64 {
    if value < 0f64 {value.ceil()} else {value.floor()}
}

fn create_display(z: &Zumber) -> String{

    let vec_0: String; if z.vec.get(0).is_some() {vec_0 = z.vec.get(0).expect("lies").to_string()} else {vec_0 = "".to_string()}
    let vec_1; if z.vec.get(1).is_some() {vec_1 = ", ".to_string()+z.vec.get(1).expect("lies").to_string().as_str()} else {vec_1 = "".to_string()}
    z.value.to_string()+" : [len: "+z.length.to_string().as_str()+", oper: "+z.operation.to_string().as_str()+"] ["+vec_0.as_str()+vec_1.as_str()+"]"
}

impl std::hash::Hash for Zumber {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.value/0.0000001f64).round().to_bits().hash(state);
        //(self.value.to_bits()&0xfffffffff000000).hash(state);
        //&0xffffffffffffffff
    }
}

impl PartialEq<Self> for Zumber {
    fn eq(&self, other: &Self) -> bool {
        if (self.value - other.value).abs() < 0.00000001f64 { true } else { false }
    }
}

impl Eq for Zumber {}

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
            Operation::Hypot() => format!("hypot({},{})",s1,s2),
            Operation::Log() => format!("log({})",s1),
            Operation::BellNumbers() => format!("bellNumbers({})",s1),
            Operation::Catalan() => format!("catalan({})",s1),
            Operation::Composition() => format!("composition({},{})",s1,s2),
            Operation::Combinations() => format!("combinations({},{})",s1,s2),
            Operation::LGamma() => format!("lgamma({})",s1),
            Operation::Erf() => format!("erf({})",s1),
            Operation::Zeta() => format!("zeta({})",s1),
            Operation::ACos() => format!("acos({})",s1),
            Operation::ACosh() => format!("acosh({})",s1),
            Operation::ASin() => format!("asin({})",s1),
            Operation::ASinh() => format!("asinh({})",s1),
            Operation::ATan() => format!("atan({})",s1),
            Operation::ATanh() => format!("atanh({})",s1),
            Operation::Cos() => format!("cos({})",s1),
            Operation::Cosh() => format!("cosh({})",s1),
            Operation::Cot() => format!("cot({})",s1),
            Operation::Coth() => format!("coth({})",s1),
            Operation::Csc() => format!("csc({})",s1),
            Operation::Csch() => format!("csch({})",s1),
            Operation::Sec() => format!("sec({})",s1),
            Operation::Sech() => format!("sech({})",s1),
            Operation::Sin() => format!("sin({})",s1),
            Operation::Sinh() => format!("sinh({})",s1),
            Operation::Tan() => format!("tan({})",s1),
            Operation::Tanh() => format!("tanh({})",s1),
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
        Zumber { value: 0f64, operation: Operation::Einheit(), length: 1, vec: Vec::new(), position: 0, ends_with_percent: false, allows_implicit_mult: false }
    }

    fn operate(operation: Operation, val1_id: usize, val2_id: Option<usize>, tree: &Tree<Zumber>) -> Option<Zumber> {

        let mut ret = match operation {
            Operation::Einheit() => {return None}
            Operation::Grouping() => {let z1 = &tree.i_sorted_nodes[val1_id]; let mut z = Zumber {value: z1.value, operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                 z
            }
            Operation::Cube() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.powi(3)), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Sqrt() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.sqrt()), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Cbrt() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.cbrt()), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Fix() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: fix(z1.value), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Ceil() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (z1.value.ceil()), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Hypot() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                let mut z = Zumber {value: sqrt(z1.value.powi(2)+z2.value.powi(2)), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Log() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.log(E), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::BellNumbers() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.value <= 0f64 {return None;}
                let mut z = Zumber {value: f64::from(bell_number(i32(z1.value)?)?), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Catalan() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.value.round() != z1.value {return None}
                let mut z = Zumber {value: (catalan(z1.value)), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Composition() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.value.round() != z1.value {return None}
                let mut z = Zumber {value: composition(z1.value, z2.value), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Combinations() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                let mut z = Zumber {value: binomial_coefficient(z1.value, z2.value), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::LGamma() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.ln_gamma().0, operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Erf() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.erf(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Zeta() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: (zeta(z1.value)*10f64.powi(10)).trunc()/(10f64.powi(10)), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ACos() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.acos(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ACosh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.acosh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ASin() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.asin(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ASinh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.asinh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ATan() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.atan(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::ATanh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.atanh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Cos() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.cos(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Cosh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.cosh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Cot() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.tan(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Coth() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.tanh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Csc() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.sin(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Csch() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.sinh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Sec() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.cos(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Sech() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: 1f64/z1.value.cosh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Sin() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.sin(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Sinh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.sinh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Tan() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.tan(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Tanh() => {let z1 = &tree.i_sorted_nodes[val1_id];
                let mut z = Zumber {value: z1.value.tanh(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: true};
                z.vec.push(val1_id);
                z
            }
            Operation::Factorial() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 3 {return None}
                if z1.value < 0.0 {return None}
                let mut z = Zumber {value: (z1.value+1f64).gamma(), operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: z1.allows_implicit_mult};
                z.vec.push(val1_id);
                z
            }
            Operation::Exponentiation() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 3 {return None}
                if z2.operation.prec() > 5 {return None}
                let mut z = Zumber {value: (z1.value).powf(z2.value), operation, length: z1.length + z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: z1.allows_implicit_mult};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::UnaryMinus() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: -z1.value, operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z
            }
            Operation::BitwiseNot() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: f64::from(!i32(z1.value)?), operation, length: tree.i_sorted_nodes[val1_id].length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: false, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z
            }
            Operation::UnaryPercentage() => {let z1 = &tree.i_sorted_nodes[val1_id];
                if z1.operation.prec() > 5 {return None}
                let mut z = Zumber {value: z1.value/100f64, operation, length: z1.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: true, allows_implicit_mult: z1.allows_implicit_mult};
                z.vec.push(val1_id);
                z
            }
            Operation::ImplicitMultiplication() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.ends_with_percent || z1.operation.prec() > 7 {return None}
                if z2.operation.prec() > 7 || z2.operation.prec() == 5 {return None}
                if !(z1.operation.prec() <= 3 || z2.allows_implicit_mult ) {return None}
                let mut z = Zumber {value: z1.value*z2.value, operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: z1.allows_implicit_mult};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Multiply() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value*z2.value, operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Divide() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value/z2.value, operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Modulo() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 8 {return None}
                if z2.operation.prec() > 7 {return None}
                let mut z = Zumber {value: z1.value - z2.value * ((z1.value / z2.value).floor().is_finite().then(|| {z1.value / z2.value}).or_else(|| {Some(0f64)})?), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Add() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 9 || z1.ends_with_percent {return None}
                if z2.operation.prec() > 8 {return None}
                let z3 = if z2.operation.prec() == 6 { z1.value*(z2.value/100f64) } else {z2.value};
                let mut z = Zumber {value: z1.value+z3, operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::Subtract() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 9 || z1.ends_with_percent {return None}
                if z2.operation.prec() > 8 {return None}
                let z3 = if z2.operation.prec() == 6 { z1.value*(z2.value/100f64) } else {z2.value};
                let mut z = Zumber {value: z1.value-z3, operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitShiftLeft() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                if z1.value > 4294967295f64 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?.wrapping_shl(i32(z2.value)? as u32)), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitShiftRight() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                if z1.value > 4294967295f64 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?.wrapping_shr(i32(z2.value)? as u32)), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::LogicShiftRight() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 11 {return None}
                if z2.operation.prec() > 10 {return None}
                if z2.value < 0f64 {return None}
                let mut z = Zumber {value: f64::from(u32::from_be_bytes(i32(z1.value)?.to_be_bytes()).unbounded_shr(i32(z2.value)? as u32)), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitAnd() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 12 {return None}
                if z2.operation.prec() > 11 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?&i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitXor() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 13 {return None}
                if z2.operation.prec() > 12 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?^i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
                z.vec.push(val1_id);
                z.vec.push(val2_id?);
                z
            }
            Operation::BitOr() => {let z1 = &tree.i_sorted_nodes[val1_id]; let z2 = &tree.i_sorted_nodes[val2_id?];
                if z1.operation.prec() > 14 {return None}
                if z2.operation.prec() > 13 {return None}
                let mut z = Zumber {value: f64::from(i32(z1.value)?|i32(z2.value)?), operation, length: z1.length+z2.length, vec: Vec::new(), position: tree.i_sorted_nodes.last().unwrap().position, ends_with_percent: z2.ends_with_percent, allows_implicit_mult: false};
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