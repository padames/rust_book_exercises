use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};
use exercises::Company;
use std::error::Error;

fn add_employee_menu(company: &mut Company) -> Result<(), Box<dyn Error>> {
    loop {
        let name: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("New employee name?")
            .interact_text()?;

        let mut menu_choices = company.departments.clone();
        menu_choices.push("Done");

        loop {
            println!("Assign {} to one or more departments:", name);
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Choose 'Done' to add a different employee")
                .items(&menu_choices)
                .interact()?;

            if selection == menu_choices.len() - 1 {
                break;
            }

            let department_selection = company.departments[selection];
            company.add_employee_to_department(&name, &department_selection);
        }
        if !Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Another employee?")
            .default(true)
            .show_default(true)
            .interact()?
        {
            break;
        }
    }

    Ok(())
}

fn mention_employees_per_department(company: &Company)  {
    let mut departments = company.departments.clone();
    departments.sort();

    for (i, department) in departments.iter().enumerate() {
        println!("{} {}", i + 1, department);
        if let Some(employees) = company.teams.get(*department) {
            let mut sorted_employees: Vec<&str> = employees.iter().map(String::as_str).collect();
            sorted_employees.sort_unstable();
            for (j, employee) in sorted_employees.iter().enumerate() {
                println!(" {} {}", j + 1, employee);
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
        let choice = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Choose an option")
            .items(options)
            .interact()?;

        println!("========================");

        match choice {
            0 => {
                _ = add_employee_menu(&mut company)?;
            }
            1 => {
                mention_employees_per_department(&company);
            }
            2 => break,
            _ => unreachable!(),
        }
    }

    Ok(())
}
