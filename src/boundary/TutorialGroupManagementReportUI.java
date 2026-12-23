package boundary;

import utility.Menu;

public class TutorialGroupManagementReportUI {

    private final Menu menu = new Menu("Tutorial Group Management Reports");

    public TutorialGroupManagementReportUI() {
        menu.add("Generate Tutorial Group Summary Report");
        menu.add("Generate Student Waiting List Report");
        menu.add("Exit");
    }

    public int tutorialGroupManagementReportMenu() {
        return menu.displayAndGetChoice();
    }

}
