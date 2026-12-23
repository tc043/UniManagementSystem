package control;

import boundary.UniSystemUI;
import entity.University;
import utility.UI;

/**
 *
 * @author Team
 */
public class UniSystem {

    private static final UniSystemUI ui = new UniSystemUI();
    private final StudentRegistrationManagementSubsystem srms;
    private final ProgrammeCourseSubsystem pcs;
    private final TutorialGroupManagementSubsystem tgms;
    private final TeachingAssignmentSubsystem tas;
    private final University university;

    public UniSystem(University university) {
        this.university = university;
        this.srms = new StudentRegistrationManagementSubsystem(university);
        this.pcs = new ProgrammeCourseSubsystem(university.getFacultyList(), new CodeReferences(university));
        this.tgms = new TutorialGroupManagementSubsystem(university);
        this.tas = new TeachingAssignmentSubsystem(university);
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.uniSystemMenu()) {
                case 1 ->
                    srms.run();
                case 2 -> {
                    pcs.run();
                    university.refreshCombinedLists();
                }
                case 3 ->
                    tgms.run();
                case 4 ->
                    tas.run();
                case 5 ->
                    exit = true;
            }
        }
        UI.exit();
    }
}
