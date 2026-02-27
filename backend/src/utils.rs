use crate::data_models::Scope;

pub fn find_new_scope<T: Scope + Clone, A: Scope + Clone>(look_for: &[T], look_in: &[A]) -> Vec<T> {
    let mut new = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a.id() == elem_b.id() {
                found = true;
            }
        }
        if !found {
            new.push(elem_a.clone());
        }
    }
    new
}

pub fn find_modified_scope<T: Scope + Clone, A: Scope + Clone>(look_for: &[T], look_in: &[A]) -> Vec<T> {
    let mut modified = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a.id() == elem_b.id() &&
                (elem_a.optional() != elem_b.optional() ||
                elem_a.purpose() != elem_b.purpose()) {
                found = true;
            }
        }
        if found {
            modified.push(elem_a.clone());
        }
    }
    modified
}

pub fn find_new<T: Eq + Clone>(look_for: &[T], look_in: &[T]) -> Vec<T> {
    let mut new = vec![];
    for elem_a in look_for.into_iter() {
        let mut found = false;
        for elem_b in look_in.into_iter() {
            if elem_a == elem_b {
                found = true;
            }
        }
        if !found {
            new.push(elem_a.clone());
        }
    }
    new
}