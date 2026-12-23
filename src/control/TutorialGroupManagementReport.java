package control;

import adt.DoublyLinkedList;
import boundary.TutorialGroupManagementReportUI;
import entity.Programme;
import entity.Student;
import entity.TutorialGroup;
import java.util.HashSet;
import java.util.Set;
import utility.UI;

public class TutorialGroupManagementReport {

    public static final TutorialGroupManagementReportUI ui
            = new TutorialGroupManagementReportUI();
    private final DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private final DoublyLinkedList<Programme> programmeList;
    private final DoublyLinkedList<Student> studentList;

    public TutorialGroupManagementReport(
            DoublyLinkedList<TutorialGroup> tutorialGroupList,
            DoublyLinkedList<Programme> programmeList,
            DoublyLinkedList<Student> studentList) {
        this.tutorialGroupList = tutorialGroupList;
        this.programmeList = programmeList;
        this.studentList = studentList;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.tutorialGroupManagementReportMenu()) {
                case 1 ->
                    generateTutorialGroupSummaryReport();
                case 2 ->
                    generateStudentWaitingListReport();
                case 3 ->
                    exit = true;
            }
            // Add more report generation methods as needed
        }
        UI.exit();
    }

    private void generateTutorialGroupSummaryReport() {
        UI.nextSlide();
        System.out.println(
                "+------------------------- Tutorial Group Summary Report "
                + "-------------------------+");
        int grandTotalGroups = tutorialGroupList.size();
        int grantTotalCapacity = 0;
        int grantTotalEnrolledStudents = 0;
        Set<Student> onRoll = new HashSet<>();
        for (Student student : studentList) {
            onRoll.add(student);
        }
        // Iterate through each programme

        System.out.println("\nTotal Tutorial Groups : " + grandTotalGroups);
        System.out.println("\nTutorial Groups By Programme : ");
        for (Programme programme : programmeList) {
            int totalGroups = 0;
            int totalCapacity = 0;
            int totalEnrolledStudents = 0;
            System.out.println(String.format("\n%-10s %-10s ",
                    "Programme ", programme.getProgrammeId()));

            // Get tutorial group list for the current programme
            System.out.println("===============");
            DoublyLinkedList<TutorialGroup> tutorialGroups
                    = programme.getTutorialGroupList();

            for (TutorialGroup tutorialGroup : tutorialGroups) {
                totalGroups++;
                totalCapacity += tutorialGroup.getCapacity();
                totalEnrolledStudents += countOnRoll(tutorialGroup, onRoll);
            }

            System.out.println(String.format(" %-35s %-3d ",
                    "Total Number of Tutorial Groups  : ",
                    totalGroups));
            System.out.println(String.format(" %-35s %-3d ",
                    "Total Capacity of Tutorial Groups: ",
                    totalCapacity));
            System.out.println(String.format(" %-35s %-3d ",
                    "Total Number of Enrolled Students: ",
                    totalEnrolledStudents));
            System.out.println(
                    "-------------------------------------------\n");

            grantTotalCapacity += totalCapacity;
            grantTotalEnrolledStudents += totalEnrolledStudents;
        }
        System.out.println(String.format("%-20s", 
                " Overall Summary"));
        System.out.println(
                "------------------------------------------------");
        System.out.println(String.format(
                " %-35s %-3d ", 
                "Total Number of All Tutorial Groups   : ",
                grandTotalGroups));
        System.out.println(String.format(" %-35s %-3d ", 
                "Total Capacity of All Tutorial Groups : ", 
                grantTotalCapacity));
        System.out.println(String.format(" %-35s %-3d ", 
                "Total Number of All Enrolled Students : ", 
                grantTotalEnrolledStudents));
        System.out.println(
                "------------------------------------------------\n");

        System.out.println("+--------------------------------- End Of Report "
                + "---------------------------------+");
        UI.pressToCont();
    }

    /** An older data file can have blacklisted students in a group. They don't count. */
    private static int countOnRoll(TutorialGroup tutorialGroup, Set<Student> onRoll) {
        int count = 0;
        for (Student student : tutorialGroup.getEnrolledStudents()) {
            if (onRoll.contains(student)) {
                count++;
            }
        }
        return count;
    }

    private void generateStudentWaitingListReport() {
        UI.nextSlide();
        System.out.println("+-------------------------- Student Waiting List"
                + " Report --------------------------+");
        int totalWaitingListQueue = 0;
        System.out.println("\nTotal Of Students In Waiting List Queue :\n");
        for (Programme programme : programmeList) {
            int waitingListSize = programme.getWaitingListQueue().size();
            System.out.println(String.format("%-10s %-10s %3d", 
                    "Programme ", programme.getProgrammeId(), 
                    waitingListSize));
            totalWaitingListQueue += waitingListSize;
        }

        System.out.println("---------------------------------------------");
        System.out.println(String.format(
                "%-21s %3d\n", "Overall       ", 
                totalWaitingListQueue));

        System.out.println("+--------------------------------- End Of Report "
                + "---------------------------------+");
        UI.pressToCont();
    }

}
