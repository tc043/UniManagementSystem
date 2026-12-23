package control;

import boundary.TeachingAssignmentUI;
import entity.University;
import utility.UI;

public class TeachingAssignmentSubsystem {
    private static final TeachingAssignmentUI ui = new TeachingAssignmentUI();
    private final CourseTutorManagement courseTutorManagement;
    private final TutorManagement tutorManagement;
    private final TeachingAssignmentReport teachingAssignmentReport;

    public TeachingAssignmentSubsystem(University university) {
        courseTutorManagement = new CourseTutorManagement(
                university.getTutorList(), university.getTutorCourseList(), university.getTutorialGrpCourseList(),
                university.getTutorialGroupList(), university.getCourseList(), university.getFacultyList());
        tutorManagement = new TutorManagement(
                university.getTutorList(), university.getTutorialGroupList(), university.getTutorialGrpsTutorList(),
                university.getTutorCourseList(), university.getTutorialGrpCourseList());
        teachingAssignmentReport = new TeachingAssignmentReport(
                university.getTutorList(), university.getTutorCourseList(), university.getTutorialGrpsTutorList());
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.TeachingAssignmentMenu()) {
                case 1 ->
                    tutorManagement.run();
                case 2 ->
                    courseTutorManagement.run();
                case 3 ->
                    teachingAssignmentReport.run();
                case 4 ->
                    exit = true;
            }
        }
        UI.exit();
    }
}
