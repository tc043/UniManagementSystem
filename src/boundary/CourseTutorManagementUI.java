package boundary;

import adt.DoublyLinkedList;
import entity.Course;
import entity.Tutor;
import entity.TutorCourseAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import utility.Input;
import utility.Menu;
import utility.UI;
import java.util.StringJoiner;

public class CourseTutorManagementUI {

    private final Menu menu = new Menu("Teaching Assignment Management | Course Tutor Management");
    private final Menu subMenu = new Menu("Teaching Assignment Management | Course Tutor Management | Search / List tutor for a course");

    public CourseTutorManagementUI() {
        menu.add("Assign tutor to courses");
        menu.add("Add tutor to a tutorial group for a course");
        menu.add("Search tutor for a course");
        menu.add("List tutors and tutorial groups for a course");
        menu.add("Exit");

        subMenu.add("Search tutor by course Id");
        subMenu.add("List all tutor added in courses");
        subMenu.add("Exit");

    }

    public int CourseTutorManagementMenu() {
        return menu.displayAndGetChoice();
    }

    /** The tutor with the ID that the user types, or null. */
    public Tutor getTutorId(DoublyLinkedList<Tutor> tutorList) {
        System.out.print("Enter tutor Id :");
        String tutorId = Input.nextLine().trim().toUpperCase();
        for (Tutor e : tutorList) {
            if (e.getTutorId().equals(tutorId)) {
                return e;
            }
        }
        return null;
    }

    /** The course with the code that the user types, or null. */
    public Course getCourseId(DoublyLinkedList<Course> courseList) {
        System.out.print("Enter course Id :");
        String course = Input.nextLine().trim().toUpperCase();
        for (Course e : courseList) {
            if (e.getCourseCode().equals(course)) {
                return e;
            }
        }
        return null;
    }

    public TutorCourseAssociation inputTutorCourse(String tutor, String courseId) {
        while (true) {
            System.out.print("Enter Tutor Type (Lecture/Tutorial/Practical): ");
            String tutorType = Input.nextLine().trim().toUpperCase();
            if (tutorType.equals("LECTURE") || tutorType.equals("TUTORIAL") || tutorType.equals("PRACTICAL")) {
                return new TutorCourseAssociation(tutor, courseId, tutorType);
            }
            System.out.println("Invalid tutor type. Please enter either 'Lecture', 'Tutorial', or 'Practical'.");
        }
    }

    /** The group with the ID that the user types, or null. */
    public TutorialGroup getTutorialGroup(DoublyLinkedList<TutorialGroup> tutorialList) {
        System.out.print("Enter Tutorial group No :");
        String groupId = Input.nextLine().trim().toUpperCase();
        for (TutorialGroup e : tutorialList) {
            if (e.getGroupId().equals(groupId)) {
                return e;
            }
        }
        return null;
    }

    public String inputCourseCode() {
        System.out.print("Enter Course Code: ");
        return Input.nextLine().trim().toUpperCase();
    }

    /** The rows of the group that have no tutor yet. */
    public DoublyLinkedList<TutorialGrpCourseAssociation> getTutorialGrpTutor(
            DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList, String tutorialGrp) {
        DoublyLinkedList<TutorialGrpCourseAssociation> withoutTutor = new DoublyLinkedList<>();
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getTutorid() == null && e.getGroupId().equals(tutorialGrp)) {
                withoutTutor.add(e);
            }
        }
        return withoutTutor;
    }

    public TutorialGrpCourseAssociation inputTutorsTutorialGrp(String tutorialGrp) {
        String courseCode = inputCourseCode();
        System.out.print("Enter Tutor Id: ");
        String tutorId = Input.nextLine().trim().toUpperCase();
        return new TutorialGrpCourseAssociation(tutorialGrp, courseCode, tutorId);
    }

    public int SearchTutorCourseMenu() {
        return subMenu.displayAndGetChoice();
    }

    /** The tutors of the course with the code that the user types. */
    public DoublyLinkedList<TutorCourseAssociation> getTutorsFromCourse(
            DoublyLinkedList<TutorCourseAssociation> tutorCourseList) {
        String courseCode = inputCourseCode();
        DoublyLinkedList<TutorCourseAssociation> found = new DoublyLinkedList<>();
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getCourseCode().equals(courseCode)) {
                found.add(e);
            }
        }
        return found;
    }

    /** Each tutor once, with the codes of the tutor's courses. */
    public void displayTutorCourseList(DoublyLinkedList<TutorCourseAssociation> tutorCourseList) {
        if (tutorCourseList.isEmpty()) {
            UI.message("No tutors added to courses.");
            return;
        }
        UI.title("List of tutors added to courses");
        System.out.println("Tutor ID    Course Codes");
        DoublyLinkedList<String> printed = new DoublyLinkedList<>();
        for (TutorCourseAssociation e : tutorCourseList) {
            if (!printed.contains(e.getTutorId())) {
                printed.add(e.getTutorId());
                System.out.println(e.getTutorId() + "       " + courseCodesOf(e.getTutorId(), tutorCourseList));
            }
        }
    }

    private static String courseCodesOf(String tutorId, DoublyLinkedList<TutorCourseAssociation> tutorCourseList) {
        StringJoiner codes = new StringJoiner(", ");
        for (TutorCourseAssociation e : tutorCourseList) {
            if (e.getTutorId().equals(tutorId)) {
                codes.add(e.getCourseCode());
            }
        }
        return codes.toString();
    }

    public void displayTutorialGrpCourseList(DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList) {
        if (tutorialGrpCourseList.isEmpty()) {
            UI.message("No tutor added in a courses.");
            return;
        }
        UI.title("List of tutor added in courses");
        System.out.println("Course          Tutorial Group       Tutor Id");
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            String tutorId = e.getTutorid() == null ? "-" : e.getTutorid();
            System.out.println(e.getCourseCode() + "             " + e.getGroupId() + "                   " + tutorId);
        }
    }
}
