package control;

import adt.DoublyLinkedList;
import boundary.CourseTutorManagementUI;
import entity.Course;
import entity.Tutor;
import entity.TutorCourseAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import utility.UI;

public class CourseTutorManagement {

    private static final CourseTutorManagementUI ui = new CourseTutorManagementUI();
    private final DoublyLinkedList<Tutor> tutorList;
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList;
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<Course> courseList;

    public CourseTutorManagement(DoublyLinkedList<Tutor> tutorList,
            DoublyLinkedList<TutorCourseAssociation> tutorCourseList,
            DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList,
            DoublyLinkedList<TutorialGroup> tutorialGroupList,
            DoublyLinkedList<Course> courseList) {
        this.tutorList = tutorList;
        this.tutorCourseList = tutorCourseList;
        this.tutorialGrpCourseList = tutorialGrpCourseList;
        this.tutorialGroupList = tutorialGroupList;
        this.courseList = courseList;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.CourseTutorManagementMenu()) {
                case 1 ->
                    AssignTutorToCourse();
                case 2 ->
                    AssignTutorToTutGrp();
                case 3 -> {
                    if (tutorCourseList.isEmpty()) {
                        UI.nextSlide();
                        UI.message("No tutors added to courses.");
                    } else {
                        SearchTutorCourse();
                    }
                }
                case 4 ->
                    ListTutorsAndTutorialGrp();
                case 5 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private static void messageOnNextSlide(String message) {
        UI.nextSlide();
        UI.message(message);
    }

    private boolean teaches(String tutorId, String courseCode) {
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getCourseCode().equals(courseCode) && e.getTutorId().equals(tutorId)) {
                return true;
            }
        }
        return false;
    }

    private void AssignTutorToCourse() {
        if (tutorList.isEmpty() || courseList.isEmpty()) {
            messageOnNextSlide("No tutor or course in the system.");
            return;
        }

        UI.nextSlide();
        UI.title("Tutor List Contents:");
        for (Tutor tutor : tutorList) {
            System.out.println(tutor.getTutorId());
        }
        Tutor tutor = ui.getTutorId(tutorList);
        if (tutor == null) {
            messageOnNextSlide("Tutor not exist.");
            return;
        }

        UI.nextSlide();
        UI.title("Course List Contents:");
        for (Course course : courseList) {
            System.out.println(course.getCourseCode());
        }
        Course course = ui.getCourseId(courseList);
        if (course == null) {
            messageOnNextSlide("This course does not exist.");
            return;
        }
        if (teaches(tutor.getTutorId(), course.getCourseCode())) {
            messageOnNextSlide("This tutor is already assigned to this course.");
            return;
        }

        TutorCourseAssociation tutorCourse = ui.inputTutorCourse(tutor.getTutorId(), course.getCourseCode());
        UI.nextSlide();
        if (!UI.confirmUI(tutorCourse.details())) {
            messageOnNextSlide("Assign tutor cancelled.");
            return;
        }
        tutorCourseList.add(tutorCourse);
    }

    private void AssignTutorToTutGrp() {
        if (tutorList.isEmpty()) {
            messageOnNextSlide("No tutors in the list.");
            return;
        }
        if (tutorialGrpCourseList.isEmpty()) {
            messageOnNextSlide("No tutorial group in the list.");
            return;
        }

        UI.nextSlide();
        ui.displayTutorialGrpCourseList(tutorialGrpCourseList);
        TutorialGroup group = ui.getTutorialGroup(tutorialGroupList);
        if (group == null) {
            messageOnNextSlide("Tutorial group not found.");
            return;
        }

        UI.nextSlide();
        UI.title("List tutor course Contents:");
        System.out.println("Tutor id         Course code");
        for (TutorCourseAssociation e : tutorCourseList) {
            System.out.println(e.getTutorId() + "               " + e.getCourseCode());
        }
        // The courses of the group that have no tutor yet.
        DoublyLinkedList<TutorialGrpCourseAssociation> withoutTutor
                = ui.getTutorialGrpTutor(tutorialGrpCourseList, group.getGroupId());
        if (withoutTutor.isEmpty()) {
            messageOnNextSlide("Invalid tutor to tutorial group assignment.");
            return;
        }
        TutorialGrpCourseAssociation withTutor = ui.inputTutorsTutorialGrp(group.getGroupId());
        if (!teaches(withTutor.getTutorid(), withTutor.getCourseCode())) {
            messageOnNextSlide("This tutor is invalid for this course.");
            return;
        }

        for (TutorialGrpCourseAssociation e : withoutTutor) {
            if (e.getCourseCode().equals(withTutor.getCourseCode())) {
                confirmTutorOfTutGrp(e, withTutor);
                return;
            }
        }
        messageOnNextSlide("Invalid tutor to tutorial group assignment.");
    }

    private void confirmTutorOfTutGrp(TutorialGrpCourseAssociation withoutTutor,
            TutorialGrpCourseAssociation withTutor) {
        UI.nextSlide();
        if (!UI.confirmUI(withTutor.details())) {
            UI.message("Assign tutor cancelled.");
            return;
        }
        tutorialGrpCourseList.add(withTutor);
        tutorialGrpCourseList.remove(tutorialGrpCourseList.positionOf(withoutTutor));
    }

    private void SearchTutorCourse() {
        boolean exit = false;
        while (!exit) {
            switch (ui.SearchTutorCourseMenu()) {
                case 1 ->
                    showTutorsOfCourse();
                case 2 -> {
                    UI.nextSlide();
                    ui.displayTutorCourseList(tutorCourseList);
                }
                case 3 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void showTutorsOfCourse() {
        UI.title("List course code contents:");
        DoublyLinkedList<String> printed = new DoublyLinkedList<>();
        for (TutorCourseAssociation e : tutorCourseList) {
            if (!printed.contains(e.getCourseCode())) {
                System.out.println(e.getCourseCode());
                printed.add(e.getCourseCode());
            }
        }

        DoublyLinkedList<TutorCourseAssociation> found = ui.getTutorsFromCourse(tutorCourseList);
        UI.nextSlide();
        if (found.isEmpty()) {
            UI.message("No tutors found for the specified course.");
            return;
        }
        for (TutorCourseAssociation e : found) {
            System.out.println("Tutor Id: " + e.getTutorId());
            System.out.println("Tutor Type: " + e.getTutorType());
            System.out.println();
        }
    }

    private void ListTutorsAndTutorialGrp() {
        UI.nextSlide();
        ui.displayTutorialGrpCourseList(tutorialGrpCourseList);
    }
}
