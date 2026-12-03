use dialoguer::{Input,Select};
use std::error::Error;
use exercises::Company;

fn add_employee_menu(company: &mut Company) -> Result<(), Box<dyn Error>> {
    'outer: loop {
        let name: String = Input::new()
            .with_prompt("New emplopyee name?")
            .interact_text()
            .unwrap();

        'inner: loop {

            let mut menu_choices = company.departments.clone();
            menu_choices.push("Done");

            println!("Assign {} to one or more departments:", name );
            let selection = Select::new()
                .with_prompt(format!("Choose 'Done' to add a different employee" ))
                .items(&menu_choices)
                .interact()?;

            if selection == menu_choices.len() - 1 {
                break 'inner;
            }
            
            let department_selection = company.departments[selection];
            company.add_employee_to_department(&name,&department_selection);
        
        }
        let more_entries: String = Input::new()
            .with_prompt("Another employee? [y/N]")
            .validate_with(|input: &String| -> Result<(), &str> {
                if input.starts_with(&['Y','y', 'N','n']){
                    Ok(())
                } else {
                    Err("I will take that as a No.")
                }
            })
            .interact()
            .unwrap();

        if more_entries.starts_with(&['Y','y']) {
            continue 'outer;
        }
        else {
            break 'outer;
        }
    }

    Ok(())
}

fn mention_employees_per_department(company: &Company) -> () {
    
    let mut departments = company.departments.clone();
    departments.sort();

    for (i, department) in departments.iter().enumerate() {
        println!("{} {}", { let k = i+1; k}, department);
        if let Some(employees) = company.teams.get(&department.to_string()) {
            let mut employees = employees.clone();
            employees.sort();
            for (j, employee) in employees.iter().enumerate() {
                 println!("  {} {}", {let k = j + 1; k}, employee)
            } 
        } else {
            println!("  No employees yet");
        }
    }
}


fn main() -> Result<(), Box<dyn Error>> {

    let options = ["Add employee", "List employees by department", "Exit"];

    let mut company = Company::new();

    println!("========================");
    loop {
        let choice = Select::new()
            .with_prompt("Choose an option")
            .items(options)
            .interact()?;

        println!("========================");

        match choice {
            0 => { _ = add_employee_menu(&mut company)?;} 
            1 => { mention_employees_per_department(&company);}
            2 => break,
            _ => unreachable!(),
        }
    }

    Ok(())
}
