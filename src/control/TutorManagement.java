package control;

import adt.DoublyLinkedList;
import boundary.TutorManagementUI;
import entity.Tutor;
import entity.TutorCourseAssociation;
import entity.TutorTutorialGrpAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import utility.UI;

public class TutorManagement {

    private static final TutorManagementUI ui = new TutorManagementUI();
    private final DoublyLinkedList<Tutor> tutorList;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList;
    private final DoublyLinkedList<TutorCourseAssociation> tutorCourseList;
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList;

    public TutorManagement(DoublyLinkedList<Tutor> tutorList, 
            DoublyLinkedList<TutorialGroup> tutorialGroupList,
            DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList,
            DoublyLinkedList<TutorCourseAssociation> tutorCourseList,
            DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList) {
        this.tutorList = tutorList;
        this.tutorialGroupList = tutorialGroupList;
        this.tutorialGrpsTutorList = tutorialGrpsTutorList;
        this.tutorCourseList = tutorCourseList;
        this.tutorialGrpCourseList = tutorialGrpCourseList;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.TutorManagementMenu()) {
                case 1 -> {
                    if (hasTutors()) {
                        AssignTutorialGrpsTutor();
                    }
                }

                case 2 ->
                    ListTutorialGrpsTutor();

                case 3 -> {
                    if (hasTutors()) {
                        SearchCourses();
                    }
                }

                case 4 -> {
                    if (hasTutors()) {
                        FilterTutor();
                    }
                }

                case 5 ->
                    addTutor();

                case 6 -> {
                    if (hasTutors()) {
                        removeTutor();
                    }
                }

                case 7 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    /** Says so if there are no tutors. */
    private boolean hasTutors() {
        if (tutorList.isEmpty()) {
            UI.nextSlide();
            UI.message("No tutors in the list.");
            return false;
        }
        return true;
    }

    private void AssignTutorialGrpsTutor() {
        UI.nextSlide();
        System.out.println("\nTutor List Contents:");
        for (Tutor tutor : tutorList) {
            System.out.println(tutor.getTutorId());
        }
        Tutor checkTutor = ui.getTutor(tutorList);
        if (checkTutor == null) {
            UI.nextSlide();
            UI.message("This tutor does not exist.");
            return;
        }

        boolean assignMore = true;
        while (assignMore) {
            System.out.println("\nList tutorial group Contents:");
            for (TutorialGroup tutorialGroup : tutorialGroupList) {
                System.out.println(tutorialGroup.getGroupId());
            }
            TutorialGroup checkTutorialGrp = ui.getTutorialGroup(tutorialGroupList);
            if (checkTutorialGrp == null) {
                UI.nextSlide();
                UI.message("This Tutorial Group does not exist.");
                return;
            }
            assignMore = assignTutorialGrp(checkTutorialGrp.getGroupId(), checkTutor.getTutorId());
        }
    }

    /** Assigns one group, after a yes. Returns whether to ask for another. */
    private boolean assignTutorialGrp(String groupId, String tutorId) {
        if (isAssigned(groupId, tutorId)) {
            UI.nextSlide();
            UI.message("This tutor is already assigned to this tutorial group.");
            UI.nextSlide();
            return true;
        }
        TutorTutorialGrpAssociation association = new TutorTutorialGrpAssociation(groupId, tutorId);
        UI.nextSlide();
        if (!UI.confirmUI(association.details())) {
            UI.message("Assign tutor cancelled.");
            return false;
        }
        tutorialGrpsTutorList.add(association);
        return UI.confirmUI("Do you want to assign more tutorial groups to this tutor?");
    }

    private boolean isAssigned(String groupId, String tutorId) {
        for (TutorTutorialGrpAssociation association : tutorialGrpsTutorList) {
            if (association.getTutorId().equals(tutorId) && association.getGroupId().equals(groupId)) {
                return true;
            }
        }
        return false;
    }

    private void ListTutorialGrpsTutor() {
        UI.nextSlide();
        ui.displayTutorialGrpTutorList(tutorialGrpsTutorList);
    }

    private void SearchCourses() {
        boolean exit = false;
        while (!exit) {
            switch (ui.SearchCoursesMenu()) {
                case 1 -> {
                    UI.nextSlide();
                    System.out.println("\nTutor List Contents:");
                    for (Tutor tutor : tutorList) {
                        System.out.println(tutor.getTutorId());
                    }
                    DoublyLinkedList<TutorCourseAssociation> courses = 
                            ui.getCourses(tutorCourseList);
                    if (!courses.isEmpty()) {
                        for (TutorCourseAssociation course : courses) {
                            System.out.println("\nCourse Code: " + course.getCourseCode());
                            System.out.println("Tutor Type: " + course.getTutorType());
                            System.out.println();

                        }
                    } else {
                        UI.nextSlide();
                        UI.message("No courses found for the specified tutor.");
                    }
                }
                case 2 -> {
                    UI.nextSlide();
                    ui.listCoursesEachTutor(tutorCourseList);
                }
                case 3 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void FilterTutor() {
        boolean exit = false;
        while (!exit) {
            switch (ui.FilterTutorMenu()) {
                case 1 ->
                    ui.displayFilterTutor(tutorList);
                case 2 -> {
                    // filter by tutor id
                    DoublyLinkedList<Tutor> filterTutorId = ui.getFilterTutorId(tutorList);
                    UI.nextSlide();
                    ui.displayFilterTutor(filterTutorId);
                }
                case 3 -> {
                    // filter by tutor name
                    DoublyLinkedList<Tutor> filterTutorName = ui.getFilterTutorName(tutorList);
                    UI.nextSlide();
                    ui.displayFilterTutor(filterTutorName);
                }
                case 4 -> {
                    // filter by tutor age
                    DoublyLinkedList<Tutor> filterTutorAge = ui.getFilterTutorAge(tutorList);
                    UI.nextSlide();
                    ui.displayFilterTutor(filterTutorAge);
                }
                case 5 -> {
                    // filter by tutor gender
                    DoublyLinkedList<Tutor> filterTutorGender = 
                            ui.getFilterTutorGender(tutorList);
                    UI.nextSlide();
                    ui.displayFilterTutor(filterTutorGender);
                }
                case 6 -> {
                    // filter by tutor education level
                    DoublyLinkedList<Tutor> filterTutorEducationLevel =
                            ui.getFilterTutorEducationLevel(tutorList);
                    UI.nextSlide();
                    ui.displayFilterTutor(filterTutorEducationLevel);
                }
                case 7 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void addTutor() {
        UI.nextSlide();
        Tutor tutor = ui.inputTutor();
        if (tutor == null) {
            UI.message("Add tutor cancelled.");
            return;
        }
        tutorList.add(tutor);
        UI.message("Tutor " + tutor.getTutorId() + " added.");
    }

    private void removeTutor() {
        UI.nextSlide();
        ui.displayFilterTutor(tutorList);
        Tutor tutor = ui.getTutor(tutorList);
        UI.nextSlide();
        if (tutor == null) {
            UI.message("This tutor does not exist.");
            return;
        }
        String tutorId = tutor.getTutorId();
        String question = "Tutor " + tutorId + ", " + tutor.getTutorName() + ", will be removed.\n"
                + countCourses(tutorId) + " course(s) and " + countGroups(tutorId)
                + " tutorial group(s) will lose this tutor.";
        if (!UI.confirmUI(question)) {
            UI.message("Remove tutor cancelled.");
            return;
        }
        removeLinks(tutorId);
        tutorList.remove(tutorList.positionOf(tutor));
        UI.message("Tutor " + tutorId + " removed.");
    }

    /** A tutor can have one course twice, with another tutor type. */
    private int countCourses(String tutorId) {
        DoublyLinkedList<String> codes = new DoublyLinkedList<>();
        for (TutorCourseAssociation e : tutorCourseList) {
            if (tutorId.equals(e.getTutorId()) && !codes.contains(e.getCourseCode())) {
                codes.add(e.getCourseCode());
            }
        }
        return codes.size();
    }

    /** The groups that have the tutor, for a course or without one. */
    private int countGroups(String tutorId) {
        DoublyLinkedList<String> groupIds = new DoublyLinkedList<>();
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (tutorId.equals(e.getTutorId()) && !groupIds.contains(e.getGroupId())) {
                groupIds.add(e.getGroupId());
            }
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (tutorId.equals(e.getTutorid()) && !groupIds.contains(e.getGroupId())) {
                groupIds.add(e.getGroupId());
            }
        }
        return groupIds.size();
    }

    /** A group keeps its courses, and can get another tutor for them. */
    private void removeLinks(String tutorId) {
        for (TutorCourseAssociation e : tutorCourseList) {
            if (tutorId.equals(e.getTutorId())) {
                tutorCourseList.remove(tutorCourseList.positionOf(e));
            }
        }
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (tutorId.equals(e.getTutorId())) {
                tutorialGrpsTutorList.remove(tutorialGrpsTutorList.positionOf(e));
            }
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (tutorId.equals(e.getTutorid())) {
                e.setTutorid(null);
            }
        }
    }
}
