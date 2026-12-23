package control;

import adt.DoublyLinkedList;
import adt.LinkedQueue;
import boundary.StudentManagementUI;
import entity.Programme;
import entity.Registrant;
import entity.Student;
import entity.StudentCourseAssociation;
import entity.TutorialGroup;
import entity.University;
import utility.Dates;
import utility.UI;

public class StudentManagement {

    private static final StudentManagementUI ui = new StudentManagementUI();
    private final LinkedQueue<Registrant> registrantQueue;
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Registrant> rejectedList;
    private final DoublyLinkedList<Student> blackList;
    private final DoublyLinkedList<Student> removedList;
    private final DoublyLinkedList<Programme> programmeList;
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<Student> waitingListHistory;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseHistory;
    private final University university;

    public StudentManagement(University university) {
        this.university = university;
        this.registrantQueue = university.getRegistrantQueue();
        this.studentList = university.getStudentList();
        this.rejectedList = university.getRejectedList();
        this.blackList = university.getBlackList();
        this.removedList = university.getRemovedList();
        this.programmeList = university.getProgrammeList();
        this.tutorialGroupList = university.getTutorialGroupList();
        this.waitingListHistory = university.getWaitingListHistory();
        this.studentCourseList = university.getStudentCourseList();
        this.studentCourseHistory = university.getStudentCourseHistory();
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.studentManagementMenu()) {
                case 1 ->
                    registration();
                case 2 ->
                    aboutStudent();
                case 3 ->
                    blackList();
                case 4 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void registration() {
        boolean exit = false;
        while (!exit) {
            switch (ui.registrationMenu()) {
                case 1 ->
                    addNewRegistrant();
                case 2 ->
                    addNewStudent(false);
                case 3 ->
                    addNewStudent(true);
                case 4 ->
                    showRejectedRegistrant();
                case 5 ->
                    setRegisStatus();
                case 6 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void addNewRegistrant() {
        UI.nextSlide();
        if (university.getRegisStatus()) {
            Registrant newRegistrant = ui.inputRegistrantDetails(programmeList, everyoneBut(null));
            if (newRegistrant == null) {
                UI.message("Invalid new registrant.");
            } else {
                UI.nextSlide();
                if (UI.confirmUI(newRegistrant.details())) {
                    registrantQueue.enqueue(newRegistrant);
                } else {
                    UI.message("Add new registrant cancelled.");
                }
            }
        } else {
            ui.showRegisStatus(false);
        }

    }

    /** The registrants in the queue and the students on the roll and on the blacklist, without one of them. */
    private DoublyLinkedList<Registrant> everyoneBut(Student one) {
        DoublyLinkedList<Registrant> others = new DoublyLinkedList<>();
        for (Registrant registrant : registrantQueue) {
            others.add(registrant);
        }
        for (Student student : DoublyLinkedList.combine(studentList, blackList)) {
            if (student != one) {
                others.add(student);
            }
        }
        return others;
    }

    private void addNewStudent(boolean manual) {
        Student newStudent;
        if (!manual) {
            do {
                if (!registrantQueue.isEmpty()) {
                    Registrant commingRegistrant = registrantQueue.dequeue();
                    newStudent = ui.approveRegistrant(commingRegistrant,
                            DoublyLinkedList.combine(studentList, blackList));
                    if (newStudent != null) {
                        studentList.add(newStudent);
                    } else {
                        rejectedList.add(commingRegistrant);
                    }
                } else {
                    UI.message("No registrant in the system.");
                    break;
                }
            } while (ui.nextStudent());

        } else {
            UI.nextSlide();
            Registrant newRegistrant = ui.inputRegistrantDetails(programmeList, everyoneBut(null));
            if (newRegistrant == null) {
                UI.message("Invalid new registrant.");
            } else {
                UI.nextSlide();
                if (UI.confirmUI(newRegistrant.details())) {
                    newStudent = new Student(newRegistrant);
                    UI.nextSlide();
                    System.out.print(newStudent.details());
                    studentList.add(newStudent);
                } else {
                    UI.message("Add new student cancelled.");
                }
            }
        }
    }

    private void showRejectedRegistrant() {
        if (!rejectedList.isEmpty()) {
            ui.showRejectedRegistrant(rejectedList);
        } else {
            UI.message("No rejected registrant in the system.");
        }
    }

    private void setRegisStatus() {
        university.setRegisStatus(ui.setToReject(university.getRegisStatus()));
    }

    private void aboutStudent() {
        boolean exit = false;
        while (!exit) {
            switch (ui.aboutStudentMenu()) {
                case 1 ->
                    showStudentList();
                case 2 ->
                    amendStudentDetails();
                case 3 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void showStudentList() {
        if (!studentList.isEmpty()) {
            ui.showStudentList(studentList);
        } else {
            UI.message("No student in the system.");
        }
        UI.exit();
    }

    private void amendStudentDetails() {
        Student getStudent = ui.getStudent(studentList);
        if (getStudent != null) {
            if (ui.amendStudentDetails(getStudent, everyoneBut(getStudent))) {
                UI.message("Student amend successful.");
            } else {
                UI.message("Student amend cancelled.");
            }
        } else {
            UI.message("Student ID not found.");
        }

    }

    private void blackList() {
        boolean exit = false;
        while (!exit) {
            switch (ui.blackList()) {
                case 1 ->
                    showBlackList();
                case 2 ->
                    addToBlackList();
                case 3 ->
                    removeFromBlackList();
                case 4 ->
                    removeStudent();
                case 5 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void showBlackList() {
        if (!blackList.isEmpty()) {
            ui.showBlackList(blackList);
        } else {
            UI.message("No student in blacklist.");
        }

    }

    private void addToBlackList() {
        UI.nextSlide();
        // show fail to pay student list, and remove student from student list
        Student blackListStudent = ui.addToBlackList(studentList);
        if (blackListStudent != null) {
            UI.nextSlide();
            if (UI.confirmUI(blackListStudent.details() + "This student will be moved to the blacklist.\n"
                    + describePlaces(blackListStudent) + "Courses and fees stay.\n")) {
                leavePlaces(blackListStudent);
                blackList.add(blackListStudent);
                studentList.remove(studentList.positionOf(blackListStudent));
            } else {
                UI.message("Add student to blacklist cancelled.");
            }
        } else {
            UI.message("Student ID not found.");
        }
    }

    private void removeFromBlackList() {
        if (!blackList.isEmpty()) {
            Student blackListStudent = ui.getStudent(blackList);
            if (blackListStudent != null) {
                UI.nextSlide();
                if (UI.confirmUI(blackListStudent.details())) {
                    studentList.add(blackListStudent);
                    blackList.remove(blackList.positionOf(blackListStudent));
                } else {
                    UI.message("Student move cancelled.");
                }
            } else {
                UI.message("Student ID not found.");
            }
        } else {
            UI.message("No student in blacklist.");
        }
    }

    private void removeStudent() {
        // move student to removed student list
        if (!blackList.isEmpty()) {
            Student blackListStudent = ui.getStudent(blackList);
            if (blackListStudent != null) {
                UI.nextSlide();
                if (UI.confirmUI(blackListStudent.details() + "This student will be removed for good.\n"
                        + describePlaces(blackListStudent) + describeCourses(blackListStudent))) {
                    leavePlaces(blackListStudent);
                    dropCourses(blackListStudent);
                    removedList.add(blackListStudent);
                    blackList.remove(blackList.positionOf(blackListStudent));
                } else {
                    UI.message("Student remove cancelled.");
                }
            } else {
                UI.message("Student ID not found.");
            }
        } else {
            UI.message("No student in blacklist.");
        }
    }

    /** The places that the student will lose, a line for each. */
    private String describePlaces(Student student) {
        StringBuilder places = new StringBuilder();
        for (TutorialGroup group : tutorialGroupList) {
            if (group.getEnrolledStudents().contains(student)) {
                places.append("The place in tutorial group ").append(group.getGroupId()).append(" will be lost");
                places.append(student.equals(group.getGroupRep()) ? ", also as representative.\n" : ".\n");
            }
        }
        for (Programme programme : programmeList) {
            if (isWaiting(student, programme)) {
                places.append("The place in the waiting list of ").append(programme.getProgrammeId());
                places.append(" will be lost.\n");
            }
        }
        return places.toString();
    }

    private static boolean isWaiting(Student student, Programme programme) {
        for (Student e : programme.getWaitingListQueue()) {
            if (e.equals(student)) {
                return true;
            }
        }
        return false;
    }

    /** Takes the student out of the tutorial group and the waiting list. */
    private void leavePlaces(Student student) {
        for (TutorialGroup group : tutorialGroupList) {
            DoublyLinkedList<Student> students = group.getEnrolledStudents();
            students.remove(students.positionOf(student));
            if (student.equals(group.getGroupRep())) {
                group.setGroupRep(null);
            }
        }
        for (Programme programme : programmeList) {
            LinkedQueue<Student> queue = programme.getWaitingListQueue();
            // Once around, without the student.
            for (int i = queue.size(); i > 0; i--) {
                Student first = queue.dequeue();
                if (!first.equals(student)) {
                    queue.enqueue(first);
                }
            }
        }
        // Back on the roll, the student can be queued again.
        waitingListHistory.remove(waitingListHistory.positionOf(student));
    }

    private String describeCourses(Student student) {
        int courses = 0;
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getStudentId().equals(student.getStudentId())) {
                courses++;
            }
        }
        String lost = courses == 0 ? "" : courses + " course(s) will be dropped.\n";
        if (student.getTuitionFeeStatus() || student.getTuitionFee() == 0) {
            return lost;
        }
        return lost + "The tuition fee of $" + String.format("%.2f", student.getTuitionFee()) + " is still owed.\n";
    }

    /** Moves the courses to the history. The fee stays, as a debt. */
    private void dropCourses(Student student) {
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getStudentId().equals(student.getStudentId())) {
                e.setRemovedDate(Dates.today());
                studentCourseHistory.add(e);
                studentCourseList.remove(studentCourseList.positionOf(e));
            }
        }
    }
}
