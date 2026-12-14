use std::{cmp::min, thread::sleep, time::Duration};

use crate::random::rand_choice;

#[derive(Debug)]
pub struct SortState {
    pub curindex: Option<usize>,
    pub curvec: Vec<u16>,
}

fn insert_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let mut i: usize = 1;
    let arrlen = arr.len();
    while i < arrlen {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j, j - 1);
            states.push(SortState {
                curindex: Some(i),
                curvec: arr.clone(),
            });
            j -= 1;
        }
        i += 1;
    }
    states
}

fn bubble_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let mut n = arr.len();
    while n > 1 {
        let mut new_n = 0;
        for i in 1..n {
            if arr[i - 1] > arr[i] {
                arr.swap(i - 1, i);
                new_n = i;
                states.push(SortState {
                    curindex: Some(i),
                    curvec: arr.clone(),
                });
                states.push(SortState {
                    curindex: Some(i-1),
                    curvec: arr.clone(),
                });
            }
        }
        n = new_n;
    }
    states
}

fn selection_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let len = arr.len();
    for i in 0..len {
        let mut min_idx = i;
        for j in (i + 1)..len {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
            states.push(SortState {
                curindex: Some(j),
                curvec: arr.clone(),
            });
        }
        if min_idx != i {
            arr.swap(i, min_idx);
            states.push(SortState {
                curindex: Some(min_idx),
                curvec: arr.clone(),
            });
        }
    }
    states
}

fn merge(arr1: &Vec<u16>, arr2: &Vec<u16>, states: &mut Vec<SortState>) -> Vec<u16> {
    let mut merged: Vec<u16> = vec![];
    let (mut tr1, mut tr2) = (0, 0);
    let (len1, len2) = (arr1.len(), arr2.len());
    while tr1 != len1 || tr2 != len2 {
        let left = if tr1 == len1 { u16::MAX } else { arr1[tr1] };
        let right = if tr2 == len2 { u16::MAX } else { arr2[tr2] };
        if left < right {
            merged.push(left);
            tr1 += 1;
        } else {
            merged.push(right);
            tr2 += 1;
        }
    }
    return merged;
}

fn merge_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let mut divided: Vec<Vec<u16>> = arr.iter().map(|x| vec![*x]).collect();
    let arrlen = arr.len();
    for j in 0..f32::ceil(f32::log2(arrlen as f32)) as u16 {
        let mut temp: Vec<Vec<u16>> = vec![];
        let templen = divided.len();
        for i in (0..templen).step_by(2) {
            if i + 1 == templen {
                temp.push(divided[i].clone());
                break;
            }
            let merged = merge(&divided[i], &divided[i + 1], &mut states);
            temp.push(merged);
            let mut curvec: Vec<u16> = temp.iter().flatten().map(|x| *x).collect();
            let flat_divided = divided.iter().flatten().map(|x| *x).collect::<Vec<u16>>();
            let remaining = flat_divided[curvec.len()..].to_vec();
            curvec.extend(remaining);

            let step = usize::pow(2, j as u32);
            for ii in 0..step {
                states.push(SortState {
                    curindex: Some(step * i + ii),
                    curvec: curvec.clone(),
                });
            }
        }
        divided = temp;
    }
    states
}

fn partition(arr: &mut Vec<u16>, lp: usize, rp: usize, states: &mut Vec<SortState>) -> usize {
    let pivot = arr[rp];
    let mut i = lp; // boundary for elements <= pivot

    for j in lp..rp {
        if arr[j] <= pivot {
            arr.swap(i, j);
            states.push(SortState {
                curindex: Some(i),
                curvec: arr.clone(),
            });
            states.push(SortState {
                curindex: Some(j),
                curvec: arr.clone(),
            });
            i += 1;
        }
    }

    // Place pivot in its final sorted position
    arr.swap(i, rp);
    states.push(SortState {
        curindex: Some(i),
        curvec: arr.clone(),
    });

    i
}

fn quick_sort(arr: &mut Vec<u16>, lp: usize, rp: usize) -> Vec<SortState> {
    let mut states = vec![];
    if lp >= rp {
        return states;
    }

    let sp = partition(arr, lp, rp, &mut states);

    if sp > 0 {
        states.extend(quick_sort(arr, lp, sp - 1));
    }
    states.extend(quick_sort(arr, sp + 1, rp));

    states
}
fn gnome_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let mut i: usize = 0;

    while i < arrlen {
        if i == 0 || arr[i] >= arr[i - 1] {
            i += 1;
        } else {
            arr.swap(i, i - 1);
            i -= 1;
        }
        states.push(SortState {
            curindex: Some(i),
            curvec: arr.clone(),
        });
    }

    states
}

fn exchange_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    for i in 0..arrlen - 1 {
        for j in i + 1..arrlen {
            if arr[i] > arr[j] {
                arr.swap(i, j);

                states.push(SortState {
                    curindex: Some(i),
                    curvec: arr.clone(),
                });

                states.push(SortState {
                    curindex: Some(j),
                    curvec: arr.clone(),
                });
            }
        }
    }
    states
}

fn stooge_sort(
    arr: &mut Vec<u16>,
    start: usize,
    end: usize,
    mut states: Vec<SortState>,
) -> Vec<SortState> {
    let last = arr[end];
    let first = arr[start];
    if first > last {
        arr.swap(start, end);
        states.push(SortState {
            curindex: Some(start),
            curvec: arr.clone(),
        });
        states.push(SortState {
            curindex: Some(end),
            curvec: arr.clone(),
        });
    }
    if end - start + 1 > 2 {
        let t = f32::floor(((end - start + 1) as f32) / 3.0) as usize;
        states = stooge_sort(arr, start, end - t, states);
        states = stooge_sort(arr, start + t, end, states);
        states = stooge_sort(arr, start, end - t, states);
    }
    states
}

#[derive(Copy, Clone)]
pub enum SortAlgoType {
    Insert,
    Selection,
    Bubble,
    Merge,
    Quick,
    Gnome,
    Exchange,
    Stooge,
}

pub fn avail() -> Vec<SortAlgoType> {
    vec![
        SortAlgoType::Insert,
        SortAlgoType::Selection,
        SortAlgoType::Bubble,
        SortAlgoType::Merge,
        SortAlgoType::Quick,
        SortAlgoType::Gnome,
        SortAlgoType::Exchange,
        SortAlgoType::Stooge,
    ]
}

impl SortAlgoType {
    pub fn from_str(s: &str) -> Option<SortAlgoType> {
        match s {
            "insert" => Some(SortAlgoType::Insert),
            "selection" => Some(SortAlgoType::Selection),
            "bubble" => Some(SortAlgoType::Bubble),
            "merge" => Some(SortAlgoType::Merge),
            "gnome" => Some(SortAlgoType::Gnome),
            "exchange" => Some(SortAlgoType::Exchange),
            "stooge" => Some(SortAlgoType::Stooge),
            "quick" => Some(SortAlgoType::Quick),
            "random" => Some(rand_choice(avail()).unwrap()),
            _ => Some(rand_choice(avail()).unwrap()),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            SortAlgoType::Insert => "Insert Sort",
            SortAlgoType::Selection => "Selection Sort",
            SortAlgoType::Bubble => "Bubble Sort",
            SortAlgoType::Merge => "Merge Sort",
            SortAlgoType::Quick => "Quick Sort",
            SortAlgoType::Gnome => "Gnome Sort",
            SortAlgoType::Exchange => "Exchange Sort",
            SortAlgoType::Stooge => "Stooge Sort",
        }
    }
}

pub trait EmitSortStates {
    fn emit(&self, arr: &mut Vec<u16>) -> Vec<SortState>;
}

impl EmitSortStates for SortAlgoType {
    fn emit(&self, arr: &mut Vec<u16>) -> Vec<SortState> {
        match self {
            SortAlgoType::Insert => insert_sort(arr),
            SortAlgoType::Merge => merge_sort(arr),
            SortAlgoType::Bubble => bubble_sort(arr),
            SortAlgoType::Selection => selection_sort(arr),
            SortAlgoType::Gnome => gnome_sort(arr),
            SortAlgoType::Exchange => exchange_sort(arr),
            SortAlgoType::Stooge => stooge_sort(arr, 0, arr.len() - 1, vec![]),
            SortAlgoType::Quick => quick_sort(arr, 0, arr.len() - 1),
        }
    }
}
