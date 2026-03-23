/**
Scope trait
*/
pub trait Scope {
    fn id(&self) -> i32;
    fn purpose(&self) -> String;
    fn optional(&self) -> bool;
}
