package boundary;

import utility.Menu;

public class FacultyManagementUI {

    private final Menu menu = new Menu("Faculty's Programme and Course Management | Option Selection");

    public FacultyManagementUI() {
        menu.add("Programme Management");
        menu.add("Course Management");
        menu.add("Exit");
    }

    public int facutlyMenu() {
        return menu.displayAndGetChoice();
    }

}
