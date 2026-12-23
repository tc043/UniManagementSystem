package boundary;

import utility.Menu;

public class TeachingAssignmentUI {
    private final Menu menu = new Menu("Teaching Assignment Management");
    
    public TeachingAssignmentUI(){
        menu.add("Tutor Management");
        menu.add("Course Tutor Management");
        menu.add("Report");
        menu.add("Exit");
    }
    
    public int TeachingAssignmentMenu() {
        return menu.displayAndGetChoice();
    }
}
