package control;

import adt.DoublyLinkedList;
import boundary.StudentRegistrationManagementReportUI;
import boundary.StudentRegistrationManagementReportUI.Registrations;
import boundary.StudentRegistrationManagementReportUI.Roster;
import entity.Course;
import entity.Registrant;
import entity.Student;
import entity.StudentCourseAssociation;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import utility.UI;

public class StudentRegistrationManagementReport {

    private static final StudentRegistrationManagementReportUI ui = new StudentRegistrationManagementReportUI();
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Registrant> rejectedList;
    private final DoublyLinkedList<Course> courseList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList;

    public StudentRegistrationManagementReport(DoublyLinkedList<Student> studentList, 
            DoublyLinkedList<Registrant> rejectedList, DoublyLinkedList<Course> courseList, 
            DoublyLinkedList<StudentCourseAssociation> studentCourseList) {
        this.studentList = studentList;
        this.rejectedList = rejectedList;
        this.courseList = courseList;
        this.studentCourseList = studentCourseList;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.studentRegistrationManagementReportMenu()) {
                case 1 ->
                    studentRosterReport();
                case 2 ->
                    financialSummaryReport();
                case 3 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void studentRosterReport() {
        int numAdmission = studentList.size();
        int numRejection = rejectedList.size();

        int maleAdmission = 0;
        int femaleAdmission = 0;
        int maleRejection = 0;
        int femaleRejection = 0;

        double totalPaid = 0;
        double totalUnpaid = 0;
        double totalRegistrationFee = 0;

        double totalCGPA = 0;
        double totalAdmissionCGPA = 0;
        double totalRejectionCGPA = 0;

        DoublyLinkedList<String> programCodes = new DoublyLinkedList<>();
        DoublyLinkedList<Integer> programApplications = new DoublyLinkedList<>();

        for (Student e : studentList) {
            totalCGPA += e.getHighSchoolResult();
            totalAdmissionCGPA += e.getHighSchoolResult();
            if (e.getGender().equals("M")) {
                maleAdmission++;
            } else {
                femaleAdmission++;
            }
            if (e.getRegisFeeStatus()) {
                totalPaid += e.getRegistrationFee();
            } else {
                totalUnpaid += e.getRegistrationFee();
            }
            totalRegistrationFee += e.getRegistrationFee();

            String programCode = e.getChosenProgramme();
            int index = programCodes.positionOf(programCode);
            if (index == -1) {
                programCodes.add(programCode);
                programApplications.add(1);
            } else {
                programApplications.set(index, programApplications.get(index) + 1);
            }
        }

        for (Registrant e : rejectedList) {
            totalCGPA += e.getHighSchoolResult();
            totalRejectionCGPA += e.getHighSchoolResult();
            if (e.getGender().equals("M")) {
                maleRejection++;
            } else {
                femaleRejection++;
            }
            String programCode = e.getChosenProgramme();
            int index = programCodes.positionOf(programCode);
            if (index == -1) {
                programCodes.add(programCode);
                programApplications.add(1);
            } else {
                programApplications.set(index, programApplications.get(index) + 1);
            }
        }

        double avgCGPA = average(totalCGPA, studentList.size() + rejectedList.size());
        double avgAdmissionCGPA = average(totalAdmissionCGPA, studentList.size());
        double avgRejectionCGPA = average(totalRejectionCGPA, rejectedList.size());

        ui.studentRosterReport(new Roster(numAdmission, numRejection,
                maleAdmission, maleRejection, femaleAdmission, femaleRejection,
                totalPaid, totalUnpaid, totalRegistrationFee,
                avgCGPA, avgAdmissionCGPA, avgRejectionCGPA, programCodes, programApplications));
    }

    private void financialSummaryReport() {
        Map<String, Student> onRoll = new HashMap<>();
        for (Student e : studentList) {
            onRoll.put(e.getStudentId(), e);
        }
        Set<String> registered = new HashSet<>();
        DoublyLinkedList<String> courseCodes = new DoublyLinkedList<>();
        DoublyLinkedList<Integer> numRegistrations = new DoublyLinkedList<>();
        DoublyLinkedList<Double> subtotals = new DoublyLinkedList<>();
        double paidAmount = 0;
        double unpaidAmount = 0;
        for (StudentCourseAssociation e : studentCourseList) {
            Student student = onRoll.get(e.getStudentId());
            if (student == null) {
                continue;
            }
            registered.add(e.getStudentId());
            // The price of a course can change, so each enrolment has its own.
            double price = e.getPrice();
            if (student.getTuitionFeeStatus()) {
                paidAmount += price;
            } else {
                unpaidAmount += price;
            }
            int index = courseCodes.positionOf(e.getCourseCode());
            if (index == -1) {
                courseCodes.add(e.getCourseCode());
                numRegistrations.add(1);
                subtotals.add(price);
            } else {
                numRegistrations.set(index, numRegistrations.get(index) + 1);
                subtotals.set(index, subtotals.get(index) + price);
            }
        }
        DoublyLinkedList<String> coursePrices = new DoublyLinkedList<>();
        for (String code : courseCodes) {
            coursePrices.add(priceNow(code));
        }

        ui.generateRegistrationReport(new Registrations(courseList.size(), studentList.size(), registered.size(),
                courseCodes, numRegistrations, coursePrices, subtotals, paidAmount, unpaidAmount));
    }

    /** The price of a course, or "-" for one that is not there any more. */
    private String priceNow(String courseCode) {
        for (Course c : courseList) {
            if (c.getCourseCode().equals(courseCode)) {
                return String.format("%.2f", c.getPrice());
            }
        }
        return "-";
    }

    private static double average(double total, int count) {
        return count == 0 ? 0 : total / count;
    }

}
