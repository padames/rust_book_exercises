use std::{collections::HashMap};

// 1. Given a list of integers, use a vector and return the median (when
// sorted, the value in the middle position) and mode (the value that
// occurs most often; a hash map will be helpful here) of the list.


pub fn median_mode(input_data: &[i64]) -> Option<(f64, i64)> {
    if input_data.is_empty() {
        return None;
    }

    let mut values = input_data.to_vec();
    values.sort_unstable(); 

    let mid = values.len() / 2;
    let median = if values.len() % 2 == 0 {
        (values[mid - 1] as f64 + values[mid] as f64) / 2.0
    } else {
        values[mid] as f64
    };

    let mut counts = HashMap::new();
    for &value in input_data {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mode = counts
        .into_iter()
        .max_by(|(key_a, count_a), (key_b, count_b)| {
            count_a.cmp(count_b)   // cmp returns Ordering::Less, Ordering::Greater or
                                   // Ordering::Equal
            .then_with(|| key_b.cmp(key_a)) // on a tie, prefer the smaller key
        })
        .unwrap()
        .0; // the key that corresponds to the max count value

    Some((median, mode))
}



// 2. Convert strings to pig latin. The first consonant of each word is moved
// to the end of the word and ay is added, so first becomes irst-fay. Words
// that start with a vowel have hay added to the end instead (apple becomes
// apple-hay). Keep in mind the details about UTF-8 encoding!


pub fn sentence_to_pig_latin(sentence: &str) -> String {
    let mut sentence_pig_latin = String::new();

    for w in sentence.to_string().split_whitespace() {
        if let Some(word) = word_to_pig_latin(w) {
            sentence_pig_latin.push_str(&word);
        }
    }
    sentence_pig_latin
}



fn word_to_pig_latin(original_word: &str) -> Option<String> {
    let vowels = [ 'a', 'e', 'i', 'o', 'u'];

    let mut word_iter = original_word.chars();

    if let Some(ch) = word_iter.next() { 
        if vowels.contains(&ch) {
            return Some(original_word.to_string() + "-hay");
        }
        else {
            let mut piggy_latin_word = String::new();
            let mut next_ch = word_iter.next();
            while next_ch != None  {
                if let Some(c) = next_ch {
                    piggy_latin_word.push(c);
                }
                next_ch = word_iter.next();
            }
            return Some(piggy_latin_word + "-fay");
        }
    }
    None
}




// 3. Using a hash map and vectors, create a text interface to allow a user to
// add employee names to a department in a company; for example, “Add
// Sally to Engineering” or “Add Amir to Sales.” Then let the user retrieve
// a list of all people in a department or all people in the company by
// department, sorted alphabetically.

#[derive(Debug)]
pub struct Company {
    pub teams: HashMap<String, Vec<String>>,
    pub departments: Vec<&'static str>,
}

impl Company {
    pub fn new() -> Self {
        Self {
            teams: HashMap::new(),
            departments: vec!["Engineering", "Accounting", "Human Resources", "Research & Development", "Administration", "Sales", "Operations", "Marketing", "Financing", "Maintenance", "IT", "Unassigned"],
        }
    }

    // Each name must be unique, when entering a real homonym add an initial or number to
    // differentiate them
    // The department is assumed to be valid
    pub fn add_employee_to_department(& mut self, employee_name: &str, department: &str) -> (){ 
       
        let employee_dept_head_count = self.teams.get(department).iter().count();
        self.teams.entry(department.to_string())
        .and_modify(|employees| if !employees.contains(&employee_name.to_string()) {
            employees.push(employee_name.to_string()) 
        })
        .or_insert( vec![ employee_name.to_owned()] ); // first employee
        if self.teams.get(department).iter().count() == employee_dept_head_count {
            println!("Employee {employee_name} already exist in {department}. No duplicates allowed.");
        }

    }
}
 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_and_mode_odd_number_of_elements() {
        let input_data_unsorted = [ 1, -1, 0];
        let expected_median = 0.0;
        let expected_mode = -1;
        if let Some((calc_median, calc_mode)) = median_mode(&input_data_unsorted) {
            assert_eq!(calc_median, expected_median);
            assert_eq!(calc_mode, expected_mode);
        }
    }

    #[test]
    fn median_and_mode_even_number_of_elements() {
        let input_data_unsorted = [4, -5, 3, 0];
        let expected_median = ( 0.0 + 3.0) / 2.0 as f64;
        let expected_mode = -5 as i64;
        if let Some((calc_median, calc_mode)) = median_mode(&input_data_unsorted) {
            assert_eq!(calc_median, expected_median);
            assert_eq!(calc_mode, expected_mode);
        }
    }

    #[test]
    fn median_and_mode_correct_long_list() {
        let input_data_long_list = [1,0,1,1,0,1];
        let expected_median = (1.0 + 1.0) / 2.0 as f64;
        let expected_mode = 1 as i64;
        assert_eq!(Some((expected_median, expected_mode)), median_mode(&input_data_long_list));
    }


    #[test]
    fn median_and_mode_correct_long_odd_numbered_list() {
        let input_data_long_list = [1,0,2,0,2];
        let expected_median = 1.0 as f64;
        let expected_mode = 0 as i64;
        assert_eq!(Some((expected_median, expected_mode)), median_mode(&input_data_long_list));
    }


    #[test]
    fn median_an_mode_correct_for_list_forty_numbers_unsorted() {
        
        let field_values = [ -5, 0, 3, -1, 5, -2, 1, -4, 3, 4, 2, 10, 1, 0, -4, 2, 10, -9, 10, 5, -3,
            1, 10, -8, 1, -2, -7, 4, 5, 9, -8, 10, -9, 9, -1, -3, 6, 7, -4, 10 ];
        let expected_median = 1.0 as f64;
        let expected_mode = 10 as i64; // repeats 6 times
        assert_eq!(Some((expected_median, expected_mode)), median_mode(&field_values));   
    }


    #[test]
    fn word_to_pig_latin_when_first_letter_is_a_vowel() {
        
        let input_word = "adam";
        let expected_word = "adam-hay".to_string();
        assert_eq!( word_to_pig_latin(input_word), Some(expected_word));
    }

    #[test]
    fn word_to_pig_latin_when_first_letter_is_not_a_vowel() {

        let input_word = "garden";
        let expected_word = "arden-fay".to_string();
        assert_eq!( word_to_pig_latin(input_word), Some(expected_word));
    }

    #[test]
    fn word_to_pig_latin_returns_none_for_empty_string() {
        assert_eq!( word_to_pig_latin(""), None);
    }


    #[test]
    fn adds_new_employee_to_new_department() {
        let new_employee = "John Doe";
        let new_department = "Accounting";
        let mut expected_result = HashMap::new();
        expected_result.insert(new_department.to_string(), vec![new_employee.to_string()]);

        let company = Company::new();
        let company = company.add_employee_to_department(new_employee, new_department);
        
        assert_eq!(company.teams, expected_result );
    }

    #[test]
    fn adds_another_new_employee_to_existing_department() {

        let mut expected_result = HashMap::new();
        expected_result.insert("Accounting".to_string(), vec![String::from("John Doe")]);
        expected_result.entry(String::from("Accounting")).and_modify(|v| v.push(String::from("Mary Brown")));

        let company = Company::new();
        let company = company.add_employee_to_department("John Doe", "Accounting");
        let company = company.add_employee_to_department("Mary Brown", "Accounting");

        assert_eq!(company.teams, expected_result);
    }

}
