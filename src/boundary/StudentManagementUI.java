package boundary;

import adt.DoublyLinkedList;
import entity.Programme;
import entity.Registrant;
import entity.Student;
import java.time.LocalDate;
import java.util.regex.*;
import utility.Dates;
import utility.Input;
import utility.Menu;
import utility.UI;

public class StudentManagementUI {

    private final Menu menu = new Menu("Student Registration Management | Student Management");
    private final Menu subMenu1 = new Menu("Student Registration Management | Student Management | Registration");
    private final Menu subMenu2 = new Menu("Student Registration Management | Student Management | About Student");
    private final Menu subMenu3 = new Menu("Student Registration Management | Student Management | Blacklist");

    public StudentManagementUI() {
        menu.add("Registration");
        menu.add("About Student");
        menu.add("Blacklist");
        menu.add("Exit");

        subMenu1.add("Add New Registrant");
        subMenu1.add("Add New Student From Registrant Queue");
        subMenu1.add("Add New Student Manually");
        subMenu1.add("Rejected Registrant");
        subMenu1.add("Set Registration Status");
        subMenu1.add("Exit");

        subMenu2.add("Show Student List");
        subMenu2.add("Amend Student Details");
        subMenu2.add("Exit");

        subMenu3.add("Show Blacklist");
        subMenu3.add("Add Student to Blacklist");
        subMenu3.add("Remove Student from Blacklist");
        subMenu3.add("Remove Student");
        subMenu3.add("Exit");
    }

    public int studentManagementMenu() {
        return menu.displayAndGetChoice();
    }

    public int registrationMenu() {
        return subMenu1.displayAndGetChoice();
    }

    public Registrant inputRegistrantDetails(DoublyLinkedList<Programme> programmeList) {
        String chosenProgram, gender;
        double highSchoolResult;

        System.out.println("= Registrant Details =");
        String name = askName("Registrant Name  : ");
        if (name == null) {
            return null;
        }
        String email = askEmail("Registrant Email : ");
        if (email == null) {
            return null;
        }

        System.out.println("\nProgramme List   :");
        for (Programme e : programmeList) {
            System.out.println("- " + e.getProgrammeId() + ": " + e.getProgrammeName());
        }
        while (true) {
            System.out.print("Chosen Program ID: ");
            chosenProgram = Input.nextLine().trim().toUpperCase();
            boolean validProgramme = false;
            for (Programme e : programmeList) {
                if (e.getProgrammeId().equals(chosenProgram)) {
                    validProgramme = true;
                    break;
                }
            }
            if (validProgramme) {
                break;
            } else {
                UI.message("Invalid program.");
                if (!retry()) {
                    return null;
                }
            }
        }

        while (true) {
            System.out.print("\nGender (M/F)     : ");
            gender = Input.nextLine().trim().toUpperCase();
            if (gender.equals("M") || gender.equals("F")) {
                break;
            } else {
                UI.message("Invalid gender.");
                if (!retry()) {
                    return null;
                }
            }
        }

        while (true) {
            System.out.print("High School CGPA : ");
            try {
                highSchoolResult = Double.parseDouble(Input.nextLine());
                if (highSchoolResult >= 0 && highSchoolResult <= 4.0) {
                    break;
                } else {
                    System.out.println("Invalid CGPA.");
                    if (!retry()) {
                        return null;
                    }
                }
            } catch (NumberFormatException e) {
                System.out.println("Invalid input. Please enter a valid number.");
                if (!retry()) {
                    return null;
                }
            }
        }

        LocalDate registrationDate = Dates.today();

        boolean regisFeeStatus = UI.yesOrNo("Registration Fee Paid");

        return new Registrant(name, email, chosenProgram, registrationDate, gender, highSchoolResult, regisFeeStatus);
    }

    /** Returns null when the user gives up. */
    private String askName(String prompt) {
        while (true) {
            System.out.print(prompt);
            String name = Input.nextLine().toUpperCase();
            if (name.matches("^[a-zA-Z ]+$") && name.length() < 25) {
                return name;
            }
            UI.message("Invalid name format.");
            if (!retry()) {
                return null;
            }
        }
    }

    /** Returns null when the user gives up. */
    private String askEmail(String prompt) {
        while (true) {
            System.out.print(prompt);
            String email = Input.nextLine().trim();
            if (isValidEmail(email)) {
                return email;
            }
            UI.message("Invalid email format.");
            if (!retry()) {
                return null;
            }
        }
    }

    private boolean retry() {
        System.out.print("Press 'R' to retry or ELSE to quit: ");
        return Input.nextLine().trim().toUpperCase().equals("R");
    }

    private String select(String options) {
        System.out.println(options);
        System.out.print("Enter your selection: ");
        return Input.nextLine();
    }

    public static boolean isValidEmail(String email) {
        String regex = "^(.+)@(.+)$";
        Pattern pattern = Pattern.compile(regex);
        Matcher matcher = pattern.matcher(email);
        return matcher.matches();
    }

    public Student approveRegistrant(Registrant commingRegistrant) {
        Student newStudent = null;
        UI.nextSlide();
        System.out.println(commingRegistrant.details());
        boolean approved = UI.yesOrNo("Approve registrant?");
        UI.nextSlide();
        if (approved) {
            newStudent = new Student(commingRegistrant);
            System.out.println(newStudent.details());
            UI.message("Registrant Approved.");
            return newStudent;
        } else {
            UI.message("Registrant Rejected.");
            return newStudent;
        }
    }

    public boolean nextStudent() {
        return UI.yesOrNo("Continue?");
    }

    public void showStudentList(DoublyLinkedList<Student> studentList) {
        DoublyLinkedList<Student> sortedStudentList = new DoublyLinkedList<>();
        for(int i = 0; i < studentList.size(); i++){
            sortedStudentList.add(studentList.get(i));
        }
        boolean exit = false;
        while (!exit) {
            sortedStudentList.sort();
            System.out.println("*Sorted by registered date*");
            switch (select("[1]All\n[2]Recent Ten(10)\n[3]Oldest Ten(10)\n[4]Fail Registration Fee Payment\n"
                    + "[5]Fail Tuition Fee Payment\n[Else]Exit")) {
                case "1" -> {
                    UI.nextSlide();
                    sortedStudentList.sort();
                    System.out.println("All Students:");
                    System.out.println("=========================================================================");
                    System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
                    System.out.println("=========================================================================");
                    System.out.print(sortedStudentList);
                    System.out.println("=========================================================================");
                }
                case "2" -> {
                    UI.nextSlide();
                    sortedStudentList.reverse();
                    DoublyLinkedList<Student> topTenStudentList = new DoublyLinkedList<>();
                    for (int i = 0; i < Math.min(10, sortedStudentList.size()); i++) {
                        topTenStudentList.add(sortedStudentList.get(i));
                    }
                    System.out.println("Recent Ten Students:");
                    System.out.println("=========================================================================");
                    System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
                    System.out.println("=========================================================================");
                    System.out.print(topTenStudentList);
                    System.out.println("=========================================================================");
                }
                case "3" -> {
                    UI.nextSlide();
                    sortedStudentList.sort();
                    DoublyLinkedList<Student> bottomTenStudentList = new DoublyLinkedList<>();
                    for (int i = 0; i < Math.min(10, sortedStudentList.size()); i++) {
                        bottomTenStudentList.add(sortedStudentList.get(i));
                    }
                    System.out.println("Oldest Ten Students:");
                    System.out.println("=========================================================================");
                    System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
                    System.out.println("=========================================================================");
                    System.out.print(bottomTenStudentList);
                    System.out.println("=========================================================================");
                }
                case "4" -> {
                    UI.nextSlide();
                    sortedStudentList.sort();
                    DoublyLinkedList<Student> unPaidStudentList = new DoublyLinkedList<>();
                    for (Student e : sortedStudentList) {
                        if (!(e.getRegisFeeStatus())) {
                            unPaidStudentList.add(e);
                        }
                    }
                    if (!unPaidStudentList.isEmpty()) {
                        System.out.println("Students who Fail Registration Fee Payment:");
                        System.out.println("=========================================================================");
                        System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
                        System.out.println("=========================================================================");
                        System.out.print(unPaidStudentList);
                        System.out.println("=========================================================================");
                    } else {
                        UI.message("Nothing.");
                        System.out.println("");
                    }

                }
                case "5" -> {
                    UI.nextSlide();
                    sortedStudentList.sort();
                    DoublyLinkedList<Student> unPaidStudentList = new DoublyLinkedList<>();
                    for (Student e : sortedStudentList) {
                        if (!(e.getTuitionFeeStatus())) {
                            unPaidStudentList.add(e);
                        }
                    }
                    if (!unPaidStudentList.isEmpty()) {
                        System.out.println("Students who Fail Tuition Fee Payment:");
                        System.out.println("=========================================================================");
                        System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
                        System.out.println("=========================================================================");
                        System.out.print(unPaidStudentList);
                        System.out.println("=========================================================================");
                    } else {
                        UI.message("Nothing.");
                        System.out.println("");
                    }
                }
                default ->
                    exit = true;
            }
        }
    }

    public boolean setToReject(boolean regisStatus) {
        showRegisStatus(regisStatus);
        return UI.yesOrNo("Switch registration status?") ? !regisStatus : regisStatus;
    }

    public void showRegisStatus(boolean regisStatus) {
        if (regisStatus) {
            UI.message("Registration now is open.");
        } else {
            UI.message("Registration now is close.");
        }
    }

    public int aboutStudentMenu() {
        return subMenu2.displayAndGetChoice();
    }

    public Student getStudent(DoublyLinkedList<Student> studentList) {
        Student s = null;
        // search student by id
        System.out.print("Enter student ID: ");
        String studentId = Input.nextLine().trim().toUpperCase();
        if (!studentList.isEmpty()) {
            for (Student e : studentList) {
                if (e.getStudentId().equals(studentId)) {
                    s = e;
                }
            }
        }
        return s;
    }

    /** Whether the student was changed. */
    public boolean amendStudentDetails(Student s) {
        while (true) {
            UI.nextSlide();
            System.out.println(s.details());
            System.out.println("*Select edit section*");
            String section = select("[1]Personal Information\n[2]Fee Payment Status\n[Else]Exit");
            UI.nextSlide();
            if (section.equals("1")) {
                String field = select("[1]Name\n[2]Email\n[Else]Back");
                if (field.equals("1")) {
                    return amendName(s);
                } else if (field.equals("2")) {
                    return amendEmail(s);
                }
            } else if (section.equals("2")) {
                String fee = select("[1]Registration Fee Payment Status\n[2]Tuition Fee Payment Status\n[Else]Back");
                if (fee.equals("1")) {
                    return amendRegisFeeStatus(s);
                } else if (fee.equals("2")) {
                    return amendTuitionFeeStatus(s);
                }
            } else {
                return false;
            }
        }
    }

    private boolean amendName(Student s) {
        UI.nextSlide();
        System.out.println("Original Name: " + s.getName());
        String newName = askName("Enter new name for student: ");
        if (newName == null || !confirmChange(s.getName(), newName)) {
            return false;
        }
        s.setName(newName);
        return true;
    }

    private boolean amendEmail(Student s) {
        UI.nextSlide();
        System.out.println("Original Email: " + s.getEmail());
        String newEmail = askEmail("Enter new email for student: ");
        if (newEmail == null || !confirmChange(s.getEmail(), newEmail)) {
            return false;
        }
        s.setEmail(newEmail);
        return true;
    }

    private boolean amendRegisFeeStatus(Student s) {
        boolean switched = confirmSwitch("Registration Fee Payment Status", s.getRegisFeeStatus());
        if (switched) {
            s.setRegisFeeStatus(!s.getRegisFeeStatus());
        }
        return switched;
    }

    private boolean amendTuitionFeeStatus(Student s) {
        if (s.getTuitionFeeStatus() && s.getTuitionFee() == 0) {
            UI.message("This student has no tuition fee to pay.");
            return false;
        }
        boolean switched = confirmSwitch("Tuition Fee Payment Status", s.getTuitionFeeStatus());
        if (switched) {
            s.setTuitionFeeStatus(!s.getTuitionFeeStatus());
        }
        return switched;
    }

    private boolean confirmChange(String original, String changed) {
        UI.nextSlide();
        System.out.println("Original: " + original);
        System.out.println("New     : " + changed);
        return UI.yesOrNo("Confirm modification?");
    }

    private boolean confirmSwitch(String label, boolean paid) {
        UI.nextSlide();
        System.out.println(label + ": " + (paid ? "Paid" : "Unpaid"));
        return UI.yesOrNo("Switch this payment status?");
    }

    public int blackList() {
        return subMenu3.displayAndGetChoice();
    }

    public void showBlackList(DoublyLinkedList<Student> blackList) {
        UI.nextSlide();
        blackList.sort();
        System.out.println("=========================================================================");
        System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
        System.out.println("=========================================================================");
        System.out.print(blackList);
        System.out.println("=========================================================================");
        UI.pressToCont();
    }

    public Student addToBlackList(DoublyLinkedList<Student> studentList) {
        Student blackListStudent = null;
        studentList.sort();
        boolean potentialBlackList = false;
        DoublyLinkedList<Student> failToPayStudentList1 = new DoublyLinkedList<>();
        for (Student e : studentList) {
            if (!e.getRegisFeeStatus()) {
                if (e.getRegisFeeDueDate().isBefore(Dates.today())) {
                    failToPayStudentList1.add(e);
                }
            }
        }
        if (!failToPayStudentList1.isEmpty()) {
            System.out.println("Fail to pay registration fee: ");
            System.out.println("=========================================================================");
            System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
            System.out.println("=========================================================================");
            System.out.print(failToPayStudentList1);
            System.out.println("=========================================================================");
            potentialBlackList = true;
        } else {
            UI.message("No student fail to pay registration fee.");
        }
        DoublyLinkedList<Student> failToPayStudentList2 = new DoublyLinkedList<>();
        for (Student e : studentList) {
            if (!e.getTuitionFeeStatus()) {
                if (e.getTuitionFeeDueDate() != null
                        && e.getTuitionFeeDueDate().isBefore(Dates.today())) {
                    failToPayStudentList2.add(e);
                }
            }
        }
        if (!failToPayStudentList2.isEmpty()) {
            System.out.println("Fail to pay tuition fee: ");
            System.out.println("=========================================================================");
            System.out.println(String.format("| %-20s | %-10s | %-10s | %-20s |", "Student Name", "Student ID", "Programme", "Registration Date"));
            System.out.println("=========================================================================");
            System.out.print(failToPayStudentList2);
            System.out.println("=========================================================================");
            potentialBlackList = true;
        } else {
            UI.message("No student fail to pay tuition fee.");
        }

        if (potentialBlackList) {
            DoublyLinkedList<Student> failToPayStudentList = DoublyLinkedList.combine(failToPayStudentList1, failToPayStudentList2);
            System.out.println("\n*Search for adding to blacklist*");
            blackListStudent = getStudent(failToPayStudentList);

        } else {
            UI.pressToCont();
        }
        return blackListStudent;
    }

    public void showRejectedRegistrant(DoublyLinkedList<Registrant> rejectedList) {
        UI.nextSlide();
        rejectedList.sort();
        System.out.println("===================================================================================");
        System.out.println(String.format("| %-20s | %-20s | %-10s | %-20s |", "Registrant Name", "Email", "Programme", "Registration Date"));
        System.out.println("===================================================================================");
        System.out.print(rejectedList);
        System.out.println("===================================================================================");
        UI.pressToCont();
    }
}
