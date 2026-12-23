package control;

import adt.DoublyLinkedList;
import boundary.TutorialGroupAdministrationUI;
import entity.Programme;
import entity.Student;
import entity.TutorTutorialGrpAssociation;
import entity.TutorialGroup;
import entity.TutorialGrpCourseAssociation;
import entity.University;
import utility.UI;

public class TutorialGroupAdministration {

    private static final TutorialGroupAdministrationUI ui = new TutorialGroupAdministrationUI();
    private static final int MAX_GROUPS_TO_ADD = 100;
    private static final int MAX_CAPACITY = 1000;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<Programme> programmeList;
    private final DoublyLinkedList<Student> waitingListHistory;
    private final DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList;
    private final DoublyLinkedList<TutorTutorialGrpAssociation> tutorialGrpsTutorList;

    public TutorialGroupAdministration(University university) {
        this.tutorialGroupList = university.getTutorialGroupList();
        this.programmeList = university.getProgrammeList();
        this.waitingListHistory = university.getWaitingListHistory();
        this.tutorialGrpCourseList = university.getTutorialGrpCourseList();
        this.tutorialGrpsTutorList = university.getTutorialGrpsTutorList();
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.tutorialGroupAdministrationMenu()) {
                case 1 -> handleCreationAndModification();
                case 2 -> assignRepresentative();
                case 3 -> showGroupInformation();
                case 4 -> exit = true;
            }
        }
        UI.exit();
    }

    private void handleCreationAndModification() {
        boolean exit = false;
        while (!exit) {
            switch (ui.creationAndModificationMenu()) {
                case 1 -> createTutorialGroup();
                case 2 -> removeTutorialGroup();
                case 3 -> mergeTutorialGroup();
                case 4 -> customizeCapacity();
                case 5 -> exit = true;
            }
        }
        UI.exit();
    }

    /** Asks for a programme. Says so and returns null when there is none with that ID. */
    private Programme askProgramme() {
        Programme programme = ui.getProgramme(programmeList);
        if (programme == null) {
            UI.message("Programme not found.");
        }
        return programme;
    }

    /** Asks for a group of the programme. Says so and returns null when there is none, or none with that ID. */
    private TutorialGroup askGroup(Programme programme) {
        DoublyLinkedList<TutorialGroup> groups = programme.getTutorialGroupList();
        if (groups.isEmpty()) {
            UI.message("No group in the List.");
            return null;
        }
        TutorialGroup group = ui.getTutorialGroup(groups);
        if (group == null) {
            UI.message("Group not found.");
        }
        return group;
    }

    private void showGroupsOf(Programme programme) {
        System.out.println("\nGroup List : ");
        ui.showGroups(programme.getTutorialGroupList());
    }

    private void addToLists(TutorialGroup group, Programme programme) {
        programme.getTutorialGroupList().add(group);
        tutorialGroupList.add(group);
    }

    private void removeFromLists(TutorialGroup group, Programme programme) {
        DoublyLinkedList<TutorialGroup> groups = programme.getTutorialGroupList();
        groups.remove(groups.positionOf(group));
        tutorialGroupList.remove(tutorialGroupList.positionOf(group));
    }

    private int countCourses(String groupId) {
        DoublyLinkedList<String> codes = new DoublyLinkedList<>();
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getGroupId().equals(groupId) && !codes.contains(e.getCourseCode())) {
                codes.add(e.getCourseCode());
            }
        }
        return codes.size();
    }

    /** The tutors of a group, for a course or without one. */
    private int countTutors(String groupId) {
        DoublyLinkedList<String> tutorIds = new DoublyLinkedList<>();
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (e.getGroupId().equals(groupId) && !tutorIds.contains(e.getTutorId())) {
                tutorIds.add(e.getTutorId());
            }
        }
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getGroupId().equals(groupId) && e.getTutorid() != null && !tutorIds.contains(e.getTutorid())) {
                tutorIds.add(e.getTutorid());
            }
        }
        return tutorIds.size();
    }

    /** The courses and tutors of a group go with it. */
    private void removeLinks(String groupId) {
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getGroupId().equals(groupId)) {
                tutorialGrpCourseList.remove(tutorialGrpCourseList.positionOf(e));
            }
        }
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (e.getGroupId().equals(groupId)) {
                tutorialGrpsTutorList.remove(tutorialGrpsTutorList.positionOf(e));
            }
        }
    }

    /** What the second group loses in a merge, because the first group has its own. */
    private String describeLosses(TutorialGroup group1, TutorialGroup group2) {
        StringBuilder losses = new StringBuilder();
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (!e.getGroupId().equals(group2.getGroupId()) || e.getTutorid() == null) {
                continue;
            }
            TutorialGrpCourseAssociation same = findCourse(group1.getGroupId(), e.getCourseCode());
            if (same != null && same.getTutorid() != null && !same.getTutorid().equals(e.getTutorid())) {
                losses.append("\nTutor ").append(same.getTutorid()).append(" keeps ").append(e.getCourseCode())
                        .append(", and tutor ").append(e.getTutorid()).append(" loses it.");
            }
        }
        Student rep1 = group1.getGroupRep();
        Student rep2 = group2.getGroupRep();
        if (rep1 != null && rep2 != null && !rep1.equals(rep2)) {
            losses.append("\nStudent ").append(rep1.getStudentId()).append(" stays representative, and student ")
                    .append(rep2.getStudentId()).append(" does not.");
        }
        return losses.toString();
    }

    /** Gives the courses and tutors of one group to another, each once. */
    private void moveLinks(String fromId, String toId) {
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (!e.getGroupId().equals(fromId)) {
                continue;
            }
            TutorialGrpCourseAssociation same = findCourse(toId, e.getCourseCode());
            if (same == null) {
                e.setGroupId(toId);
            } else if (same.getTutorid() == null) {
                same.setTutorid(e.getTutorid());
            }
        }
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (e.getGroupId().equals(fromId) && !hasTutor(toId, e.getTutorId())) {
                e.setGroupId(toId);
            }
        }
        // What the other group had already.
        removeLinks(fromId);
    }

    private TutorialGrpCourseAssociation findCourse(String groupId, String courseCode) {
        for (TutorialGrpCourseAssociation e : tutorialGrpCourseList) {
            if (e.getGroupId().equals(groupId) && e.getCourseCode().equals(courseCode)) {
                return e;
            }
        }
        return null;
    }

    private boolean hasTutor(String groupId, String tutorId) {
        for (TutorTutorialGrpAssociation e : tutorialGrpsTutorList) {
            if (e.getGroupId().equals(groupId) && e.getTutorId().equals(tutorId)) {
                return true;
            }
        }
        return false;
    }

    private void createTutorialGroup() {
        UI.nextSlide();
        UI.title("Create Tutorial Group");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        int count = ui.inputGroupToAdd();
        if (count < 1 || count > MAX_GROUPS_TO_ADD) {
            UI.message("Number of groups must be from 1 to " + MAX_GROUPS_TO_ADD + ".");
            return;
        }

        UI.nextSlide();
        if (!UI.confirmUI(count + " new tutorial group(s) will be created.")) {
            UI.message("Group creation cancelled.");
            UI.nextSlide();
            return;
        }
        // Groups are made only now, so a cancel uses up no IDs.
        for (int i = 0; i < count; i++) {
            addToLists(new TutorialGroup(programme.getProgrammeId()), programme);
        }
        System.out.println(count + " Tutorial group(s) created successfully.");
    }

    private void removeTutorialGroup() {
        UI.nextSlide();
        UI.title("Remove Tutorial Group");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        showGroupsOf(programme);
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }

        UI.nextSlide();
        String groupId = group.getGroupId();
        if (!UI.confirmUI(group.details() + "Tutorial Group " + groupId + " will be removed.\n"
                + countCourses(groupId) + " course(s) and " + countTutors(groupId)
                + " tutor(s) will lose this group.")) {
            UI.message("Group removal cancelled.");
            return;
        }
        removeFromLists(group, programme);
        removeLinks(groupId);
        // Its students can be queued again.
        for (Student student : group.getEnrolledStudents()) {
            waitingListHistory.remove(waitingListHistory.positionOf(student));
        }
        System.out.println("Tutorial Group " + groupId + " is removed successfully. ");
    }

    private void mergeTutorialGroup() {
        UI.nextSlide();
        UI.title("Tutorial Group Merger");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        showGroupsOf(programme);
        if (programme.getTutorialGroupList().isEmpty()) {
            UI.message("No group(s) in the list.");
            return;
        }
        TutorialGroup group1 = askGroup(programme);
        if (group1 == null) {
            return;
        }
        TutorialGroup group2 = ui.getTutorialGroup(programme.getTutorialGroupList());
        if (group2 == null || group2 == group1) {
            UI.message("Group not found or duplicate group.");
            return;
        }
        int capacity = ui.enterNewCapacityForMergedGroup();
        if (!isCapacity(capacity)) {
            return;
        }

        if (!UI.confirmUI("Tutorial Groups " + group1.getGroupId() + " and " + group2.getGroupId()
                + " will be merged. " + describeLosses(group1, group2))) {
            UI.message("Merge cancelled. ");
            return;
        }
        if (group1.getEnrolledStudents().size() + group2.getEnrolledStudents().size() > capacity) {
            UI.message("Merge failed: Total enrolled students exceed capacity.");
            return;
        }
        TutorialGroup merged = new TutorialGroup(programme.getProgrammeId());
        merged.setEnrolledStudents(
                DoublyLinkedList.combine(group1.getEnrolledStudents(), group2.getEnrolledStudents()));
        merged.setCapacity(capacity);
        // The first group's one, or else the second's.
        merged.setGroupRep(group1.getGroupRep() != null ? group1.getGroupRep() : group2.getGroupRep());
        addToLists(merged, programme);
        removeFromLists(group1, programme);
        removeFromLists(group2, programme);
        moveLinks(group1.getGroupId(), merged.getGroupId());
        moveLinks(group2.getGroupId(), merged.getGroupId());
        UI.message(" Merge successful.");
    }

    /** Says so if a group can't have this capacity. */
    private static boolean isCapacity(int capacity) {
        if (capacity < 1 || capacity > MAX_CAPACITY) {
            UI.message("Capacity must be from 1 to " + MAX_CAPACITY + ".");
            return false;
        }
        return true;
    }

    private void customizeCapacity() {
        UI.nextSlide();
        UI.title("Set New Capacity");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        showGroupsOf(programme);
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        int capacity = ui.enterNewCapacity();
        if (!isCapacity(capacity)) {
            return;
        }
        int enrolled = group.getEnrolledStudents().size();
        if (capacity < enrolled) {
            UI.message("Capacity cannot be below the " + enrolled + " enrolled student(s).");
            return;
        }

        UI.nextSlide();
        if (!UI.confirmUI(group.details() + "The capacity of tutorial Group " + group.getGroupId()
                + " will be customized.")) {
            UI.message("Customization cancelled.");
            return;
        }
        group.setCapacity(capacity);
        System.out.println("The capacity of tutorial Group " + group.getGroupId()
                + " has been customized to " + capacity + ".");
    }

    private void assignRepresentative() {
        boolean exit = false;
        while (!exit) {
            switch (ui.assignRepresentativeMenu()) {
                case 1 -> addRepresentative();
                case 2 -> modifyRepresentative();
                case 3 -> removeRepresentative();
                case 4 -> exit = true;
            }
        }
        UI.exit();
    }

    private void addRepresentative() {
        UI.nextSlide();
        UI.title("Assign Group Representative");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        ui.showStudentList(group.getEnrolledStudents());
        Student student = ui.getStudent(group.getEnrolledStudents());
        if (student == null) {
            UI.message("Student not found.");
            return;
        }

        UI.nextSlide();
        if (!UI.confirmUI(student.details() + student.getName()
                + " will be assigned as group representative of " + group.getGroupId())) {
            UI.message("Group Representative Assignment cancelled.");
            return;
        }
        group.setGroupRep(student);
        UI.message("\nGroup representative of " + group.getGroupId() + " is assigned successfully. ");
    }

    private void removeRepresentative() {
        UI.nextSlide();
        UI.title("Remove Group Representative");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        UI.nextSlide();
        Student groupRep = group.getGroupRep();
        if (groupRep == null) {
            UI.message("Group representative not found.");
            return;
        }

        if (!UI.confirmUI(groupRep.details() + " will be removed as group representative of "
                + group.getGroupId())) {
            UI.message("Group Representative removal cancelled.");
            return;
        }
        group.setGroupRep(null);
        UI.message(" Group representative of " + group.getGroupId() + " is removed successfully. ");
    }

    private void modifyRepresentative() {
        UI.nextSlide();
        UI.title("Change Group Representative");
        Programme programme = askProgramme();
        if (programme == null) {
            return;
        }
        TutorialGroup group = askGroup(programme);
        if (group == null) {
            return;
        }
        Student groupRep = group.getGroupRep();
        if (groupRep == null) {
            UI.message("Group representative not found.");
            return;
        }
        UI.nextSlide();
        UI.title("Group Representative of " + group.getGroupId());
        System.out.println(groupRep.details());
        UI.nextSlide();
        UI.title("New Representative");
        ui.showStudentList(group.getEnrolledStudents());
        Student student = ui.getStudent(group.getEnrolledStudents());
        if (student == null || student == groupRep) {
            UI.message("Student not found or duplicate student.");
            return;
        }

        UI.nextSlide();
        if (!UI.confirmUI(student.details() + student.getName()
                + " will be assigned as new group representative of " + group.getGroupId())) {
            UI.message("Group Representative Assignment cancelled.");
            return;
        }
        group.setGroupRep(student);
        UI.message(" New group representative of " + group.getGroupId() + " is assigned successfully.");
    }

    private void showGroupInformation() {
        if (!tutorialGroupList.isEmpty() || !programmeList.isEmpty()) {
            ui.showGroupList(tutorialGroupList, programmeList);
        }
        UI.exit();
    }
}
