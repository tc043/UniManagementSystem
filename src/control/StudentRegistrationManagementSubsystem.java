package control;

import boundary.StudentRegistrationManagementUI;
import entity.University;
import utility.UI;

public class StudentRegistrationManagementSubsystem {

    private static final StudentRegistrationManagementUI ui = new StudentRegistrationManagementUI();
    private final StudentManagement studentManagement;
    private final StudentCoursesManagement studentCoursesManagement;
    private final StudentRegistrationManagementReport report;

    public StudentRegistrationManagementSubsystem(University university) {
        studentManagement = new StudentManagement(university);
        studentCoursesManagement = new StudentCoursesManagement(
                university.getStudentList(), university.getCourseList(), university.getStudentCourseList(),
                university.getStudentCourseHistory(), university.getProgrammeCourseList());
        report = new StudentRegistrationManagementReport(
                university.getStudentList(), university.getRejectedList(), university.getCourseList(),
                university.getStudentCourseList());
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.studentRegistrationManagementMenu()) {
                case 1 ->
                    studentManagement.run();
                case 2 ->
                    studentCoursesManagement.run();
                case 3 ->
                    report.run();
                case 4 ->
                    exit = true;
            }
        }
        UI.exit();
    }
}
