// This chapter is dedicated to some collections: vectors, strings and hash maps

use std::collections::{HashMap};

// VECTORS
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `second_largest(vec: &[i32]) -> Option<i32>` that returns the second largest
// element in the array. If the array has fewer than 2 elements, return `None`.

pub fn second_largest(vec: &[i32]) -> Option<i32> {
  if vec.len() < 2 {
    return None;
  }

  let mut max: i32 = i32::MIN;
  let mut max2: i32 = i32::MIN;

  for &elem in vec {
    if elem > max {
      max2 = max;
      max = elem;
    } else if elem < max && elem > max2 {
      max2 = elem;
    }
  }
  if max2 == i32::MIN {
    return None;
  }
  return Some(max2);
}

// ----- 2 --------------------------------------
// Write a function `longest_increasing_subsequence(vec: &[i32]) -> Vec<i32>`` that finds the
// longest strictly increasing subsequence (not necessarily contiguous) in the array.
//
// For the simplicity, assume that there is only one longest increasing subsequence.

pub fn longest_increasing_subsequence(init_sequence: &[i32]) -> Vec<i32> {
  let mut dp: Vec<i32> = Vec::new();
  let mut prev: Vec<u32> = Vec::new();
  let mut max_len: i32;
  let mut elem: i32;
  let mut cur_prev: u32 = u32::MAX;

  if init_sequence.len() == 0 {
    return Vec::new();
  }

  dp.push(1);
  prev.push(u32::MAX);

  for i in 1..init_sequence.len() {
    max_len = 1;
    elem = init_sequence[i];
    cur_prev = u32::MAX;

    for j in 0..i {
      if elem > init_sequence[j] {
        if 1 + dp[j] > max_len {
          max_len = 1 + dp[j];
          cur_prev = j as u32;
        }
      }
    }
    prev.push(cur_prev);
    dp.push(max_len);
  }

  max_len = 1;
  for i in 0..dp.len() {
    if dp[i] > max_len {
      max_len = dp[i];
      cur_prev = i as u32;
    }
  }

  let mut vec = Vec::new();
  while prev[cur_prev as usize] != u32::MAX {
    vec.push(init_sequence[cur_prev as usize]);
    cur_prev = prev[cur_prev as usize];
  }
  vec.push(init_sequence[cur_prev as usize]);
  vec.reverse();
  return vec;
}

// STRINGS
// ================================================================================================

// ----- 3 --------------------------------------
// Write a function `reverse_words(sentence: &str) -> String` that reverses the order of words in a
// sentence but does not reverse the characters inside each word.

pub fn reverse_words(sentence: &str) -> String {
  sentence
    .split_whitespace()
    .rev()
    .collect::<Vec<&str>>()
    .join(" ")
}

// ----- 4 --------------------------------------
// Write a function `normalize_and_capitalize(sentence: &str) -> String` that:
// - Trims extra spaces at the beginning and end.
// - Converts multiple spaces between words into a single space.
// - Makes the first letter of every word uppercase, and every other letter lowercase, for example
//   "пРеВеД МеДвЕд -> Превед Медвед"

pub fn normalize_and_capitalize(sentence: &str) -> String {
  let mut ans: String = String::new();
  let mut state: i32 = 0;

  for ch in sentence.chars() {
    if ch.is_whitespace() {
      if state == 0 {
        continue;
      } else {
        state = 2;
      }
    } else {
      if state == 0 {
        ans.extend(ch.to_uppercase());
        state = 1;
      } else if state == 2 {
        ans.push(' ');
        ans.extend(ch.to_uppercase());
        state = 1;
      } else {
        ans.extend(ch.to_lowercase());
      }
    }
  }

  return ans;
}

// HASH SET
// ================================================================================================

// ----- 5 --------------------------------------
// Write a function `unique_chars(s: &str) -> bool` that returns true if a string has all unique
// characters (ignoring case), and false otherwise.

pub fn unique_chars(s: &str) -> bool {
  let mut chars: Vec<char> = s.to_lowercase().chars().collect();
  chars.sort();
  chars.dedup();
  return chars.len() == s.chars().count();
}

// HASH MAP
// ================================================================================================

// ----- 6 --------------------------------------
// Write a function `top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32>` that returns the `k` most
// frequent numbers in the vector. If `k` is greater than the total number of unique elements in the
// vector, return all of them.

pub fn top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32> {
  //let mut vec = nums.clone();
  if nums.is_empty() || k == 0 {
    return Vec::new();
  }
  let mut freq: HashMap<i32, usize> = HashMap::new();
  for &num in &nums {
    *freq.entry(num).or_insert(0) += 1;
  }
  let mut keys: Vec<i32> = freq.keys().copied().collect();
  keys.sort_by_key(|num| std::usize::MAX - freq[num]);

  keys
    .into_iter()
    .take(k)
    .collect()
}
