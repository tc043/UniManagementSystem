package control;

import adt.DoublyLinkedList;
import boundary.CourseTutorManagementUI;
import entity.Course;
import entity.Faculty;
import entity.ProgrammeCourseAssociation;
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
    private final DoublyLinkedList<Faculty> facultyList;

    public CourseTutorManagement(DoublyLinkedList<Tutor> tutorList,
            DoublyLinkedList<TutorCourseAssociation> tutorCourseList,
            DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList,
            DoublyLinkedList<TutorialGroup> tutorialGroupList,
            DoublyLinkedList<Course> courseList,
            DoublyLinkedList<Faculty> facultyList) {
        this.tutorList = tutorList;
        this.tutorCourseList = tutorCourseList;
        this.tutorialGrpCourseList = tutorialGrpCourseList;
        this.tutorialGroupList = tutorialGroupList;
        this.courseList = courseList;
        this.facultyList = facultyList;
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

    private boolean hasTeacher(String courseCode) {
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getCourseCode().equals(courseCode)) {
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
        if (tutorialGroupList.isEmpty()) {
            messageOnNextSlide("No tutorial group in the list.");
            return;
        }
        if (!canAssignAny()) {
            messageOnNextSlide("No tutor has a course that a group still needs.");
            return;
        }

        UI.nextSlide();
        ui.displayTutorialGrpCourseList(tutorialGrpCourseList);
        TutorialGroup group = ui.getTutorialGroup(tutorialGroupList);
        if (group == null) {
            messageOnNextSlide("Tutorial group not found.");
            return;
        }
        DoublyLinkedList<String> programmeCourses = coursesOf(group.getProgrammeId());
        DoublyLinkedList<String> withoutTutor = coursesWithoutTutor(group, programmeCourses);
        if (withoutTutor.isEmpty()) {
            messageOnNextSlide(programmeCourses.isEmpty()
                    ? "Programme " + group.getProgrammeId() + " has no courses yet."
                    : "Every course of this group has a tutor.");
            return;
        }
        if (thoseWithTeacher(withoutTutor).isEmpty()) {
            messageOnNextSlide("No tutor has a course that this group still needs.");
            return;
        }

        UI.nextSlide();
        UI.title("List tutor course Contents:");
        System.out.println("Tutor id         Course code");
        for (TutorCourseAssociation e : tutorCourseList) {
            System.out.println(e.getTutorId() + "               " + e.getCourseCode());
        }
        UI.nextSlide();
        UI.title("Courses of " + group.getGroupId() + " without a tutor");
        for (String code : withoutTutor) {
            System.out.println(code + (hasTeacher(code) ? "" : " (no tutor has this course yet)"));
        }
        String courseCode = ui.inputCourseCode();
        if (!withoutTutor.contains(courseCode)) {
            messageOnNextSlide(whyNot(courseCode, group));
            return;
        }
        if (!hasTeacher(courseCode)) {
            messageOnNextSlide("No tutor has this course yet.");
            return;
        }
        String tutorId = ui.inputTutorId();
        if (!teaches(tutorId, courseCode)) {
            messageOnNextSlide("This tutor is invalid for this course.");
            return;
        }

        TutorialGrpCourseAssociation withTutor
                = new TutorialGrpCourseAssociation(group.getGroupId(), courseCode, tutorId);
        UI.nextSlide();
        if (!UI.confirmUI(withTutor.details())) {
            UI.message("Assign tutor cancelled.");
            return;
        }
        tutorialGrpCourseList.add(withTutor);
        removeRowWithoutTutor(group.getGroupId(), courseCode);
    }

    /** Whether some group needs a tutor for a course that a tutor has. */
    private boolean canAssignAny() {
        for (TutorialGroup group : tutorialGroupList) {
            DoublyLinkedList<String> withoutTutor = coursesWithoutTutor(group, coursesOf(group.getProgrammeId()));
            if (!thoseWithTeacher(withoutTutor).isEmpty()) {
                return true;
            }
        }
        return false;
    }

    /** Those of the courses that some tutor has. */
    private DoublyLinkedList<String> thoseWithTeacher(DoublyLinkedList<String> courseCodes) {
        DoublyLinkedList<String> found = new DoublyLinkedList<>();
        for (String code : courseCodes) {
            if (hasTeacher(code)) {
                found.add(code);
            }
        }
        return found;
    }

    /** The codes of the courses that a programme has, each once. */
    private DoublyLinkedList<String> coursesOf(String programmeId) {
        DoublyLinkedList<String> codes = new DoublyLinkedList<>();
        for (Faculty faculty : facultyList) {
            for (ProgrammeCourseAssociation e : faculty.getProgrammeCourseList()) {
                if (e.getProgrammeId().equals(programmeId) && !codes.contains(e.getCourseCode())) {
                    codes.add(e.getCourseCode());
                }
            }
        }
        return codes;
    }

    /**
     * The codes of the courses that a group needs a tutor for: its rows without
     * one, then the courses of its programme that it has no row for.
     */
    private DoublyLinkedList<String> coursesWithoutTutor(TutorialGroup group,
            DoublyLinkedList<String> programmeCourses) {
        DoublyLinkedList<String> withoutTutor = new DoublyLinkedList<>();
        DoublyLinkedList<String> withTutor = new DoublyLinkedList<>();
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (!e.getGroupId().equals(group.getGroupId())) {
                continue;
            }
            DoublyLinkedList<String> codes = e.getTutorid() == null ? withoutTutor : withTutor;
            if (!codes.contains(e.getCourseCode())) {
                codes.add(e.getCourseCode());
            }
        }
        for (String code : programmeCourses) {
            if (!withoutTutor.contains(code) && !withTutor.contains(code)) {
                withoutTutor.add(code);
            }
        }
        return withoutTutor;
    }

    /** Why a course that is not among those without a tutor can't get one. */
    private String whyNot(String courseCode, TutorialGroup group) {
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getGroupId().equals(group.getGroupId()) && e.getCourseCode().equals(courseCode)) {
                return "This course already has a tutor in this group: " + e.getTutorid() + ".";
            }
        }
        return "This course is not in programme " + group.getProgrammeId() + ".";
    }

    private void removeRowWithoutTutor(String groupId, String courseCode) {
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getTutorid() == null && e.getGroupId().equals(groupId) && e.getCourseCode().equals(courseCode)) {
                tutorialGrpCourseList.remove(tutorialGrpCourseList.positionOf(e));
                return;
            }
        }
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
