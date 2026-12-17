use crate::random::{rand_choice, randint};

macro_rules! flatten {
    ($vec: ident) => {
        $vec.iter().flatten().map(|x| *x).collect()
    };
}

#[derive(Debug)]
pub struct SortState {
    pub curindex: Option<usize>,
    pub curvec: Vec<u16>,
}

macro_rules! sort_enum {
    (pub enum $name:ident {
        $($variant:ident),*,
    }) => {
        #[derive(Clone, Copy)]
        pub enum $name {
            $($variant),*
        }

        impl $name {
            pub fn name(&self) -> &'static str {
                match self {
                    $($name::$variant => concat!(stringify!($variant), "Sort")),*
                }
            }
            pub fn all() -> Vec<$name> {
                vec![$($name::$variant),*]
            }
        }
    };
}

impl SortState {
    fn emit_idx(idx: usize, curvec: &Vec<u16>, states: &mut Vec<SortState>) {
        states.push(SortState {
            curindex: Some(idx),
            curvec: curvec.clone(),
        });
    }

    fn emit_bland(curvec: &Vec<u16>, states: &mut Vec<SortState>) {
        states.push(SortState {
            curindex: None,
            curvec: curvec.clone(),
        });
    }
}

fn insert_sort(arr: &mut Vec<u16>, st: usize, end: usize) -> Vec<SortState> {
    let mut states = vec![];
    let mut i: usize = st + 1;
    let arrlen = end;
    while i < arrlen {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j, j - 1);
            SortState::emit_idx(j, arr, &mut states);
            SortState::emit_idx(j - 1, arr, &mut states);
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
                SortState::emit_idx(i, arr, &mut states);
                SortState::emit_idx(i - 1, arr, &mut states);
            }
        }
        n = new_n;
    }
    states
}

fn cocktail_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let mut l = 1;
    let mut r = arrlen;
    while l != r {
        let mut new_r = l;
        for i in l..r {
            if arr[i - 1] > arr[i] {
                arr.swap(i - 1, i);
                new_r = i;
                SortState::emit_idx(i, arr, &mut states);
            }
        }
        r = new_r;
        let mut new_l = r;
        for i in (l..r).rev() {
            if arr[i - 1] > arr[i] {
                arr.swap(i - 1, i);
                new_l = i;
                SortState::emit_idx(i, arr, &mut states);
            }
        }
        l = new_l;
        // dbg!(nf);
        // dbg!(nb);
        // sleep(Duration::from_millis(1000));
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
            SortState::emit_idx(j, arr, &mut states);
        }
        if min_idx != i {
            arr.swap(i, min_idx);
            SortState::emit_idx(min_idx, arr, &mut states);
        }
    }
    states
}

fn merge(arr1: &Vec<u16>, arr2: &Vec<u16>) -> Vec<u16> {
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
            let merged = merge(&divided[i], &divided[i + 1]);
            temp.push(merged);
            let mut curvec: Vec<u16> = flatten!(temp);
            let flat_divided: Vec<u16> = flatten!(divided);
            curvec.extend_from_slice(&flat_divided[curvec.len()..]);

            let step = usize::pow(2, j as u32);
            for ii in 0..step {
                SortState::emit_idx(step * i + ii, &curvec, &mut states);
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
            SortState::emit_idx(i, arr, states);
            SortState::emit_idx(j, arr, states);
            i += 1;
        }
    }

    // Place pivot in its final sorted position
    arr.swap(i, rp);
    SortState::emit_idx(i, arr, states);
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
        SortState::emit_idx(i, arr, &mut states);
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

                SortState::emit_idx(i, arr, &mut states);
                SortState::emit_idx(j, arr, &mut states);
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
        SortState::emit_idx(start, arr, &mut states);
        SortState::emit_idx(end, arr, &mut states);
    }
    if end - start + 1 > 2 {
        let t = f32::floor(((end - start + 1) as f32) / 3.0) as usize;
        states = stooge_sort(arr, start, end - t, states);
        states = stooge_sort(arr, start + t, end, states);
        states = stooge_sort(arr, start, end - t, states);
    }
    states
}

fn count_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states: Vec<SortState> = vec![];

    let max_val = *arr.iter().max().unwrap() as usize;
    let arr_range = max_val + 1;
    let mut cnt_arr = vec![0usize; arr_range];
    let arrlen = arr.len();

    for &num in arr.iter() {
        cnt_arr[num as usize] += 1;
    }
    for i in 1..cnt_arr.len() {
        SortState::emit_idx(i, arr, &mut states);
        cnt_arr[i] += cnt_arr[i - 1];
    }

    let mut finarr = vec![0u16; arrlen];
    SortState::emit_bland(arr, &mut states);
    for i in (0..arrlen).rev() {
        let num = arr[i];
        let idx = num as usize;
        cnt_arr[idx] -= 1;
        let spos = cnt_arr[idx];
        finarr[spos] = num;
        SortState::emit_idx(spos, &finarr, &mut states);
    }

    states
}

fn radix_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    todo!()
}

fn stalin_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let mut max: u16 = arr[0];
    let mut i: usize = 1;

    while i < arr.len() {
        if arr[i] < max {
            arr.remove(i);
            SortState::emit_idx(i, arr, &mut states);
        } else {
            max = arr[i];
            i += 1;
        }
    }

    states
}
fn bucket_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let buckets = randint(&(3 as u16), &(10 as u16)).unwrap() as usize;
    let mut bucketarr: Vec<Vec<u16>> = vec![vec![]; buckets];

    let arrmax = *arr.iter().max().unwrap() as usize;
    let arrmin = *arr.iter().min().unwrap() as usize;

    let bidenom = arrmax - arrmin + 1;

    for i in 0..arrlen {
        let num = arr[i];
        let bi = ((num as usize - arrmin) * buckets) / bidenom;
        bucketarr[bi].push(num);

        let mut displayarr: Vec<u16> = flatten!(bucketarr);
        displayarr.extend_from_slice(&arr[i..arrlen]);

        SortState::emit_idx(i, &displayarr, &mut states);
        SortState::emit_idx(bi, &displayarr, &mut states);
    }
    *arr = flatten!(bucketarr);
    let mut bst = 0;
    for i in 0..buckets {
        let blen = bucketarr[i].len();
        states.extend(insert_sort(arr, bst, bst + blen));
        bst += blen;
        SortState::emit_idx(i * buckets, arr, &mut states);
    }
    states
}

fn shell_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let mut gap = arrlen / 2;

    while gap != 0 {
        let mut i = 0;
        while i + gap != arrlen {
            SortState::emit_idx(i, &arr, &mut states);
            SortState::emit_idx(i + gap, &arr, &mut states);
            if arr[i] > arr[i + gap] {
                arr.swap(i, i + gap);
                let mut j = i;
                while j > 0 && arr[j - 1] > arr[j] {
                    arr.swap(j, j - 1);
                    SortState::emit_idx(j, arr, &mut states);
                    SortState::emit_idx(j - 1, arr, &mut states);
                    j -= 1;
                }
            }
            i += 1;
        }
        gap /= 2;
    }
    states
}


fn comb_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let mut gap = arrlen / 2;
    while gap != 1 {
        let mut i = 0;
        while i + gap != arrlen {
            if arr[i] > arr[i + gap] {
                arr.swap(i, i+gap);
                SortState::emit_idx(i, arr, &mut states);
                SortState::emit_idx(i + gap, arr, &mut states);
            }
            SortState::emit_idx(i, arr, &mut states);
            SortState::emit_idx(i + gap, arr, &mut states);
            i += 1;
        }
        gap /= 2;
    }
    states.extend(bubble_sort(arr));
    
    states
}

fn cycle_swap(arr: &mut Vec<u16>, states: &mut Vec<SortState>,  arrlen: usize, elem: u16, elemidx: usize) -> bool {
    let mut spos = 0;
    for j in 0..arrlen {
        if elem > arr[j] {
            spos += 1;
        }
        SortState::emit_idx(j, &arr.clone(), states);
    }
    if elemidx != spos {
        arr.swap(elemidx, spos);
        SortState::emit_idx(elemidx, &arr.clone(), states);
        SortState::emit_idx(spos, &arr.clone(), states);
        cycle_swap(arr, states, arrlen, arr[elemidx], elemidx)
    }
    else {
        false
    }
}

fn cycle_sort(arr: &mut Vec<u16>) -> Vec<SortState> {
    let mut states = vec![];
    let arrlen = arr.len();
    let mut i = 0;
    while i != arrlen {
        SortState::emit_idx(i, &arr.clone(), &mut states);
        cycle_swap(arr, &mut states, arrlen, arr[i], i);
        i += 1
    }
    states
}

sort_enum!(
    pub enum SortAlgoType {
        Insert,
        Shell,
        Selection,
        Bubble,
        Bucket,
        Merge,
        Quick,
        Count,
        Gnome,
        Exchange,
        Stooge,
        Cocktail,
        Stalin,
        Comb,
        // Radix,
        // Cycle,
    }
);

impl SortAlgoType {
    pub fn from_str(s: &str) -> Option<SortAlgoType> {
        match s {
            "insert" => Some(SortAlgoType::Insert),
            "selection" => Some(SortAlgoType::Selection),
            "shell" => Some(SortAlgoType::Shell),
            "bubble" => Some(SortAlgoType::Bubble),
            "merge" => Some(SortAlgoType::Merge),
            "gnome" => Some(SortAlgoType::Gnome),
            "exchange" => Some(SortAlgoType::Exchange),
            "stooge" => Some(SortAlgoType::Stooge),
            "quick" => Some(SortAlgoType::Quick),
            "count" => Some(SortAlgoType::Count),
            "comb" => Some(SortAlgoType::Comb),
            "cycle" => Some(SortAlgoType::Cycle),
            "cocktail" => Some(SortAlgoType::Cocktail),
            "cocktailshaker" => Some(SortAlgoType::Cocktail),
            "bucket" => Some(SortAlgoType::Bucket),
            "stalin" => Some(SortAlgoType::Stalin),
            "random" => Some(rand_choice(SortAlgoType::all()).unwrap()),
            _ => Some(rand_choice(SortAlgoType::all()).unwrap()),
        }
    }
}

pub trait EmitSortStates {
    fn emit(&self, arr: &mut Vec<u16>) -> Vec<SortState>;
}

impl EmitSortStates for SortAlgoType {
    fn emit(&self, arr: &mut Vec<u16>) -> Vec<SortState> {
        match self {
            SortAlgoType::Insert => insert_sort(arr, 0, arr.len()),
            SortAlgoType::Merge => merge_sort(arr),
            SortAlgoType::Bubble => bubble_sort(arr),
            SortAlgoType::Selection => selection_sort(arr),
            SortAlgoType::Gnome => gnome_sort(arr),
            SortAlgoType::Exchange => exchange_sort(arr),
            SortAlgoType::Stooge => stooge_sort(arr, 0, arr.len() - 1, vec![]),
            SortAlgoType::Quick => quick_sort(arr, 0, arr.len() - 1),
            SortAlgoType::Cocktail => cocktail_sort(arr),
            SortAlgoType::Count => count_sort(arr),
            SortAlgoType::Shell => shell_sort(arr),
            SortAlgoType::Bucket => bucket_sort(arr),
            SortAlgoType::Stalin => stalin_sort(arr),
            SortAlgoType::Comb => comb_sort(arr),
            SortAlgoType::Cycle => cycle_sort(arr),
            SortAlgoType::Radix => todo!(),
        }
    }
}
