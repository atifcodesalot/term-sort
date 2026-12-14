use std::cmp::min;
use std::collections::HashSet;
use std::fmt::Error;
use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

// generics was not used on intention to limit the usage of this crate
// to this crate only

pub fn randint(start: &u16, end: &u16) -> Result<u16, Error> {
    if start > end {
        panic!()
    }
    let res = SystemTime::now().duration_since(UNIX_EPOCH);
    match res {
        Err(e) => Err(Error),
        Ok(now) => Ok(now.as_millis() as u16 % (end - start) + start),
    }
}

pub fn rand_pop(arr: &mut Vec<u16>) -> Result<u16, Error> {
    let randi = randint(&0, &(arr.len() as u16))? as usize;
    match arr.get(randi).copied() {
        Some(elem) => {
            arr.remove(randi);
            Ok(elem)
        }
        None => Err(Error),
    }
}

pub fn get_shuffled(unt: u16, maxval: u16) -> Result<Vec<u16>, Error> {
    let mut range: Vec<u16> = (1..unt + 1).collect();
    let mut shuffled: Vec<u16> = Vec::new();
    for i in 1..unt + 1 {
        let ri = randint(&0, &unt)? as usize;
        let chosen = rand_pop(&mut range)?;
        shuffled.push(min(maxval, chosen));
    }
    Ok(shuffled)
}
