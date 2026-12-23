package boundary;

import utility.Menu;

public class StudentRegistrationManagementUI {

    private final Menu menu = new Menu("Student Registration Management");

    public StudentRegistrationManagementUI() {
        menu.add("Student Management");
        menu.add("Student Courses Management");
        menu.add("Report");
        menu.add("Exit");
    }

    public int studentRegistrationManagementMenu() {
        return menu.displayAndGetChoice();
    }
}
