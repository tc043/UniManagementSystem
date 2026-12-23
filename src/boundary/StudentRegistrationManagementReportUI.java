package boundary;

import adt.DoublyLinkedList;
import utility.Menu;
import utility.UI;

public class StudentRegistrationManagementReportUI {

    private final Menu menu = new Menu("Student Registration Management | Student Registration Management Report");

    /** The numbers in the roster report. The two lists go together: a programme and its applications. */
    public record Roster(int numAdmission, int numRejection,
            int maleAdmission, int maleRejection, int femaleAdmission, int femaleRejection,
            double totalPaid, double totalUnpaid, double totalRegistrationFee,
            double avgCGPA, double avgAdmissionCGPA, double avgRejectionCGPA,
            DoublyLinkedList<String> programCodes, DoublyLinkedList<Integer> programApplications) {
    }

    /** The numbers in the registration report. The three lists go together: a course, its registrations and its price. */
    public record Registrations(int numCourses, int numStudents,
            int numRegisteredStudents, int numUnregisteredStudents,
            DoublyLinkedList<String> courseCodes, DoublyLinkedList<Integer> numRegistrations,
            DoublyLinkedList<Double> coursePrices, double paidAmount) {
    }

    public StudentRegistrationManagementReportUI() {
        menu.add("Student Roster Report");
        menu.add("Courses Registration Report");
        menu.add("Exit");
    }

    public int studentRegistrationManagementReportMenu() {
        return menu.displayAndGetChoice();
    }

    public void studentRosterReport(Roster roster) {
        UI.nextSlide();
        int totalNumberOfRegistrant = roster.numAdmission() + roster.numRejection();
        System.out.println("[========================= Student Roster Report =========================]\n");

        // Number of Admission and Rejection
        String admissionStr = padString("Number of Admission =>", 23) + roster.numAdmission() + " (" + percent(roster.numAdmission(), roster.numAdmission() + roster.numRejection()) + "%)";
        String rejectionStr = padString("Number of Rejection =>", 23) + roster.numRejection() + " (" + percent(roster.numRejection(), roster.numAdmission() + roster.numRejection()) + "%)";
        System.out.println(admissionStr + padString("", 40 - admissionStr.length()) + rejectionStr);

        // Gender Distribution  
        String maleADistStr = padString("Male Admission      =>", 23) + roster.maleAdmission() + " (" + percent(roster.maleAdmission(), roster.numAdmission()) + "%)";
        String maleRDistStr = padString("Male Rejection      =>", 23) + roster.maleRejection() + " (" + percent(roster.maleRejection(), roster.numRejection()) + "%)";
        String femaleADistStr = padString("Female Admission    =>", 23) + roster.femaleAdmission() + " (" + percent(roster.femaleAdmission(), roster.numAdmission()) + "%)";
        String femaleRDistStr = padString("Female Rejection    =>", 23) + roster.femaleRejection() + " (" + percent(roster.femaleRejection(), roster.numRejection()) + "%)";
        System.out.println("\nGender Distribution:");
        System.out.println(maleADistStr + padString("", 40 - maleADistStr.length()) + maleRDistStr);
        System.out.println(femaleADistStr + padString("", 40 - femaleADistStr.length()) + femaleRDistStr);

        // Registrant Highschool CGPA
        String cgpaStr = "\nRegistrant Highschool CGPA: Average = " + String.format("%.2f", roster.avgCGPA());
        System.out.println(cgpaStr);
        String avgCGPAStr = "Avg Admission CGPA  => " + String.format("%.2f", roster.avgAdmissionCGPA()) + "             Avg Rejection CGPA  => " + String.format("%.2f", roster.avgRejectionCGPA());
        System.out.println(avgCGPAStr);

        // Programme Summary
        System.out.println("\nProgramme Summary:");
        System.out.println("--------------------------------------");
        for (int i = 0; i < roster.programCodes().size(); i++) {
            System.out.println("  " + padString(roster.programCodes().get(i), 10) + " | " + roster.programApplications().get(i) + " (" + percent(roster.programApplications().get(i), totalNumberOfRegistrant) + "%)");
        }
        System.out.println("--------------------------------------");

        // Registration Fee Payment Summary
        String paidStr = padString("  Amount of Paid         : ", 25) + String.format("%.2f", roster.totalPaid());
        String unpaidStr = padString("  Amount of Unpaid       : ", 25) + String.format("%.2f", roster.totalUnpaid());
        String totalFeeStr = padString("  Total Registration Fee : ", 25) + String.format("%.2f", roster.totalRegistrationFee());
        System.out.println("\nRegistration Fee Payment Summary:");
        System.out.println("--------------------------------------\n" + paidStr + "\n" + unpaidStr + "\n--------------------------------------" + "\n" + totalFeeStr);

        // End of Report
        System.out.println("\n[============================= END of Report =============================]");
    }

    public void generateRegistrationReport(Registrations registrations) {
        UI.nextSlide();

        double totalTuitionFee = 0;
        for (int i = 0; i < registrations.courseCodes().size(); i++) {
            totalTuitionFee += registrations.numRegistrations().get(i) * registrations.coursePrices().get(i);
        }

        double averageTuitionFeePerStudent = registrations.numRegisteredStudents() == 0
                ? 0 : totalTuitionFee / registrations.numRegisteredStudents();

        // Print report header
        System.out.println("[===================== Courses Registration Report =====================]\n");
        System.out.println("Number of Courses               => " + registrations.numCourses());
        System.out.println("Number of Student               => " + registrations.numStudents());
        System.out.println("Number of Student Registered    => " + registrations.numRegisteredStudents() + " (" + percent(registrations.numRegisteredStudents(), registrations.numStudents()) + "%)");
        System.out.println("Number of Student No Registered => " + registrations.numUnregisteredStudents() + " (" + percent(registrations.numUnregisteredStudents(), registrations.numStudents()) + "%)");
        System.out.println();

        // Print course apply summary
        System.out.println("Course Apply Summary:");
        System.out.println("-------------------------------------------------------------------------");
        System.out.printf("%-12s | %-18s | %-12s | %-8s%n", "Course Code", "Number of Register", "Course Price", "Subtotal");
        System.out.println("-------------------------------------------------------------------------");
        double total = 0;
        for (int i = 0; i < registrations.courseCodes().size(); i++) {
            double subtotal = registrations.numRegistrations().get(i) * registrations.coursePrices().get(i);
            System.out.printf("%-12s | %-18d | %-12.2f | %-8.2f%n", registrations.courseCodes().get(i), registrations.numRegistrations().get(i), registrations.coursePrices().get(i), subtotal);
            total += subtotal;
        }
        System.out.println("-------------------------------------------------------------------------");
        System.out.printf("%50s %.2f%n", "Total:", total);
        System.out.println("-------------------------------------------------------------------------");
        System.out.println();

        // Print tuition fee summary
        System.out.println("Tuition Fee Summary:");
        System.out.printf("Average Tuition Fee per Student => $%.2f%n", averageTuitionFeePerStudent);
        System.out.println("----------------------------------------------");
        System.out.println("  Amount of Paid         : $" + String.format("%.2f", registrations.paidAmount()));
        System.out.println("  Amount of Unpaid       : $" + String.format("%.2f", (totalTuitionFee - registrations.paidAmount())));
        System.out.println("----------------------------------------------");
        System.out.println("  Total Tuition Fee      : $" + String.format("%.2f", totalTuitionFee));
        System.out.println();

        // Print end of report
        System.out.println("[============================= END of Report =============================]");
    }

    private static int percent(int part, int whole) {
        return whole == 0 ? 0 : part * 100 / whole;
    }

    private String padString(String input, int length) {
        StringBuilder paddedString = new StringBuilder(input);
        for (int i = input.length(); i < length; i++) {
            paddedString.append(" ");
        }
        return paddedString.toString();
    }
}
