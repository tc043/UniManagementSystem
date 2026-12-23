package boundary;

import adt.DoublyLinkedList;
import entity.Tutor;
import entity.TutorCourseAssociation;
import entity.TutorTutorialGrpAssociation;
import entity.TutorialGroup;
import java.util.function.Predicate;
import utility.Input;
import utility.Menu;
import utility.UI;

public class TutorManagementUI {

    private final Menu menu = new Menu("Teaching Assignment Management | Tutor Management");
    private final Menu subMenu1 = new Menu("Teaching Assignment Management | Tutor Management | Search/List Courses by tutor Id");
    private final Menu subMenu2 = new Menu("Teaching Assignment Management | Tutor Management | Filter Tutor");

    public TutorManagementUI() {
        menu.add("Add tutorial Groups to tutor");
        menu.add("List tutorial Groups and tutor");
        menu.add("Search/List Courses by tutor Id");
        menu.add("Filter Tutor");
        menu.add("Add tutor");
        menu.add("Remove tutor");
        menu.add("Exit");

        subMenu1.add("Search Course by tutor id");
        subMenu1.add("List Course for each tutor");
        subMenu1.add("Exit");

        subMenu2.add("Display all tutor details");
        subMenu2.add("Filter by tutor id");
        subMenu2.add("Filter by tutor name");
        subMenu2.add("Filter by tutor age");
        subMenu2.add("Filter by tutor gender");
        subMenu2.add("Filter by tutor education level");
        subMenu2.add("Exit");

    }

    public int TutorManagementMenu() {
        return menu.displayAndGetChoice();
    }

    public Tutor getTutor(DoublyLinkedList<Tutor> tutorList) {
        Tutor t = null;
        //search tutor
        System.out.print("Enter Tutor Id :");
        String tutorId = Input.nextLine().trim().toUpperCase();
        if (!tutorList.isEmpty()) {
            for (Tutor e : tutorList) {
                if (e.getTutorId().equals(tutorId)) {
                    t = e;
                    break;
                }
            }
        }
        return t;
    }

    public TutorialGroup getTutorialGroup(DoublyLinkedList<TutorialGroup> tutorialGroupList) {
        TutorialGroup tg = null;
        //search tutorial group
        System.out.print("Enter Tutorial group No :");
        String groupId = Input.nextLine().trim().toUpperCase();
        if (!tutorialGroupList.isEmpty()) {
            for (TutorialGroup e : tutorialGroupList) {
                if (e.getGroupId().equals(groupId)) {
                    tg = e;
                    break;
                }
            }
        }
        return tg;
    }

    /** Asks for a new tutor. Null if the user gives up or says no. Only a yes uses up an ID. */
    public Tutor inputTutor() {
        System.out.println("= Tutor Details =");
        String name = inputDetail("Tutor Name: ", "Invalid name. It can't be empty.", answer -> !answer.isEmpty());
        if (name == null) {
            return null;
        }
        String age = inputDetail("Age (18 to 100): ",
                "Invalid age. Please enter a whole number from 18 to 100.", TutorManagementUI::isAge);
        if (age == null) {
            return null;
        }
        String gender = inputDetail("Gender (M/F): ", "Invalid gender. Please enter M or F.",
                answer -> answer.equals("M") || answer.equals("F"));
        if (gender == null) {
            return null;
        }
        String level = inputDetail("Education Level (Degree/Master/Doctorate): ",
                "Invalid education level. Please enter Degree, Master or Doctorate.",
                answer -> answer.equals("DEGREE") || answer.equals("MASTER") || answer.equals("DOCTORATE"));
        if (level == null) {
            return null;
        }
        int years = Integer.parseInt(age);
        UI.nextSlide();
        return UI.confirmUI(Tutor.details(name, years, gender, level)) ? new Tutor(name, years, gender, level) : null;
    }

    /** Asks until the answer is valid, and returns it in upper case. Null if the user gives up. */
    private static String inputDetail(String question, String invalid, Predicate<String> isValid) {
        while (true) {
            System.out.print(question);
            String answer = Input.nextLine().trim().toUpperCase();
            if (isValid.test(answer)) {
                return answer;
            }
            UI.message(invalid);
            System.out.print("Press 'R' to retry or ELSE to quit: ");
            if (!Input.nextLine().trim().toUpperCase().equals("R")) {
                return null;
            }
        }
    }

    private static boolean isAge(String answer) {
        try {
            int age = Integer.parseInt(answer);
            return age >= 18 && age <= 100;
        } catch (NumberFormatException e) {
            return false;
        }
    }

    public void displayTutorialGrpTutorList(DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList) {
        if (!tutorialGrpsTutorList.isEmpty()) {
            UI.title("List of tutorial groups added to tutor");
            for (int i = 0; i < tutorialGrpsTutorList.size(); i++) {
                TutorTutorialGrpAssociation checkTutor = tutorialGrpsTutorList.get(i);
                String currentTutorId = checkTutor.getTutorId();

                boolean alreadyPrinted = false;
                for (int j = 0; j < i; j++) {
                    if (tutorialGrpsTutorList.get(j).getTutorId().equals(currentTutorId)) {
                        alreadyPrinted = true;
                        break;
                    }
                }

                if (!alreadyPrinted) {
                    System.out.println("\nTutor ID: " + currentTutorId);
                    System.out.println("-------------------");
                    System.out.println("Tutorial Group:");
                    for (TutorTutorialGrpAssociation getCourseTutorType : tutorialGrpsTutorList) {
                        if (getCourseTutorType.getTutorId().equals(currentTutorId)) {
                            System.out.println("- " + getCourseTutorType.getGroupId());
                        }
                    }
                }
            }
        } else {
            UI.message("No tutorial groups added to tutor.");
        }
    }

    public int SearchCoursesMenu() {
        return subMenu1.displayAndGetChoice();
    }

    public DoublyLinkedList<TutorCourseAssociation> getCourses(DoublyLinkedList<TutorCourseAssociation> tutorCourseList) {
        DoublyLinkedList<TutorCourseAssociation> courses = new DoublyLinkedList<>();

        System.out.print("Enter Tutor Id: ");
        String tutorId = Input.nextLine().trim().toUpperCase();

        for (TutorCourseAssociation course : tutorCourseList) {
            if (course.getTutorId().equals(tutorId)) {
                courses.add(course);
            }
        }

        return courses;
    }

    public void listCoursesEachTutor(DoublyLinkedList<TutorCourseAssociation> tutorCourseList) {
        if (!tutorCourseList.isEmpty()) {
            UI.title("List of tutors added to courses");
            for (int i = 0; i < tutorCourseList.size(); i++) {
                TutorCourseAssociation checkTutor = tutorCourseList.get(i);
                String currentTutorId = checkTutor.getTutorId();

                // check if this tutor ID is already printed
                boolean alreadyPrinted = false;
                for (int j = 0; j < i; j++) {
                    if (tutorCourseList.get(j).getTutorId().equals(currentTutorId)) {
                        alreadyPrinted = true;
                        break;
                    }
                }

                if (!alreadyPrinted) {
                    System.out.println("\nTutor ID: " + currentTutorId);
                    System.out.println("Courses:");
                    System.out.println("-------------------");
                    for (TutorCourseAssociation getCourseTutorType : tutorCourseList) {
                        if (getCourseTutorType.getTutorId().equals(currentTutorId)) {
                            System.out.println("- " + getCourseTutorType.getCourseCode() + "    - " + getCourseTutorType.getTutorType());
                        }
                    }
                }
            }
        } else {
            UI.message("No tutors added to courses.");
        }
    }

    public int FilterTutorMenu() {
        return subMenu2.displayAndGetChoice();
    }

    public DoublyLinkedList<Tutor> getFilterTutorId(DoublyLinkedList<Tutor> tutorList) {
        String tutorId;
        DoublyLinkedList<Tutor> filteredTutors = new DoublyLinkedList<>();

        // input tutor id filter
        System.out.print("Enter tutor Id: ");
        tutorId = Input.nextLine().toUpperCase().trim();
        for (Tutor tutor : tutorList) {
            if (tutor.getTutorId().equals(tutorId)) {
                filteredTutors.add(tutor);
            }
        }
        return filteredTutors;
    }

    public DoublyLinkedList<Tutor> getFilterTutorName(DoublyLinkedList<Tutor> tutorList) {
        String tutorName;
        DoublyLinkedList<Tutor> filteredTutors = new DoublyLinkedList<>();

        // input tutor name filter
        System.out.print("Enter tutor Name (with space): ");
        tutorName = Input.nextLine().toUpperCase().trim();
        for (Tutor tutor : tutorList) {
            if (tutor.getTutorName().equals(tutorName)) {
                filteredTutors.add(tutor);
            }
        }
        return filteredTutors;

    }

    public DoublyLinkedList<Tutor> getFilterTutorAge(DoublyLinkedList<Tutor> tutorList) {
        int tutorAge;
        DoublyLinkedList<Tutor> filteredTutors = new DoublyLinkedList<>();

        // input tutor age filter
        System.out.print("Enter tutor age: ");
        try {
            tutorAge = Integer.parseInt(Input.nextLine().trim());
        } catch (NumberFormatException e) {
            // Not a number, so no tutor matches.
            return filteredTutors;
        }
        for (Tutor tutor : tutorList) {
            if (tutor.getTutorAge() == tutorAge) {
                filteredTutors.add(tutor);
            }
        }
        return filteredTutors;
    }

    public DoublyLinkedList<Tutor> getFilterTutorGender(DoublyLinkedList<Tutor> tutorList) {
        String gender;
        DoublyLinkedList<Tutor> filteredTutors = new DoublyLinkedList<>();

        // input tutor gender filter
        System.out.print("Enter tutor gender: ");
        gender = Input.nextLine().toUpperCase().trim();
        for (Tutor tutor : tutorList) {
            if (tutor.getGender().equals(gender)) {
                filteredTutors.add(tutor);
            }
        }
        return filteredTutors;

    }

    public DoublyLinkedList<Tutor> getFilterTutorEducationLevel(DoublyLinkedList<Tutor> tutorList) {
        String educationLevel;
        DoublyLinkedList<Tutor> filteredTutors = new DoublyLinkedList<>();

        // input tutor gender filter
        System.out.print("Enter tutor education background: ");
        educationLevel = Input.nextLine().toUpperCase().trim();
        for (Tutor tutor : tutorList) {
            if (tutor.getEducationLevel().equals(educationLevel)) {
                filteredTutors.add(tutor);
            }
        }
        return filteredTutors;

    }

    public void displayFilterTutor(DoublyLinkedList<Tutor> tutorList) {
        if (!tutorList.isEmpty()) {
            System.out.println("| Tutor ID | Name                      | Age | Gender | Education Level |");
            System.out.println(" -----------------------------------------------------------------------");

            for (Tutor t : tutorList) {
                // get the details of the filtered tutor
                String tutorId = t.getTutorId();
                String tutorName = UI.truncateString(t.getTutorName(), 25);
                int tutorAge = t.getTutorAge();
                String gender = t.getGender();
                String educationLevel = t.getEducationLevel();

                StringBuilder output = new StringBuilder();
                output.append(String.format("| %-8s | %-25s | %-3s | %-6s | %-15s |", tutorId, tutorName, tutorAge, gender, educationLevel));
                System.out.println(output);
            }

        } else {
            UI.message("Not Match.");
        }
    }

}
