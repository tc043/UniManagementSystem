package control;

import boundary.TutorialGroupManagementUI;
import entity.University;
import utility.UI;

public class TutorialGroupManagementSubsystem {

    private static final TutorialGroupManagementUI ui = new TutorialGroupManagementUI();
    private final TutorialGroupAdministration tutorialGroupAdministration;
    private final TutorialGroupStudentManagement tutorialGroupStudentManagement;
    private final TutorialGroupManagementReport tutorialGroupManagementReport;

    public TutorialGroupManagementSubsystem(University university) {
        tutorialGroupAdministration = new TutorialGroupAdministration(
                university.getTutorialGroupList(), university.getProgrammeList(), university.getWaitingListHistory());
        tutorialGroupStudentManagement = new TutorialGroupStudentManagement(
                university.getStudentList(), university.getProgrammeList(), university.getWaitingListHistory());
        tutorialGroupManagementReport = new TutorialGroupManagementReport(
                university.getTutorialGroupList(), university.getProgrammeList());
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.tutorialGroupManagementMenu()) {
                case 1 ->
                    tutorialGroupAdministration.run();
                case 2 ->
                    tutorialGroupStudentManagement.run();
                case 3 ->
                    tutorialGroupManagementReport.run();
                case 4 ->
                    exit = true;
            }
        }
        UI.exit();
    }
}
