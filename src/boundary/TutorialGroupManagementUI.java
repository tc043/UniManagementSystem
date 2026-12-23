package boundary;

import utility.Menu;
public class TutorialGroupManagementUI {

    private final Menu menu = new Menu("Tutorial Group Management");
    public TutorialGroupManagementUI() {
        menu.add("Tutorial Group Management");
        menu.add("Tutorial Group Student Management");
        menu.add("Report");
        menu.add("Exit");

    }

    public int tutorialGroupManagementMenu() {
        return menu.displayAndGetChoice();
    }

}
