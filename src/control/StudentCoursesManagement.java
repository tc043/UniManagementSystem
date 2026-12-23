package control;

import adt.DoublyLinkedList;
import boundary.StudentCoursesManagementUI;
import entity.Course;
import entity.Faculty;
import entity.Filter;
import entity.ProgrammeCourseAssociation;
import entity.Student;
import entity.StudentCourseAssociation;
import java.time.LocalDate;
import java.util.HashSet;
import java.util.Set;
import utility.Dates;
import utility.UI;

public class StudentCoursesManagement {

    private static final StudentCoursesManagementUI ui = new StudentCoursesManagementUI();
    private final DoublyLinkedList<Student> studentList;
    private final DoublyLinkedList<Course> courseList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseList;
    private final DoublyLinkedList<StudentCourseAssociation> studentCourseHistory;
    private final DoublyLinkedList<Faculty> facultyList;

    public StudentCoursesManagement(DoublyLinkedList<Student> studentList,
            DoublyLinkedList<Course> courseList,
            DoublyLinkedList<StudentCourseAssociation> studentCourseList,
            DoublyLinkedList<StudentCourseAssociation> studentCourseHistory,
            DoublyLinkedList<Faculty> facultyList) {
        this.studentList = studentList;
        this.courseList = courseList;
        this.studentCourseList = studentCourseList;
        this.studentCourseHistory = studentCourseHistory;
        this.facultyList = facultyList;
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.studentCoursesManagementMenu()) {
                case 1 -> courseApplication();
                case 2 -> removeStudentCourse();
                case 3 -> searchStudentCourse();
                case 4 -> listStudentCourse();
                case 5 -> courseRegistrationHistory();
                case 6 -> exit = true;
            }
        }
        UI.exit();
    }

    private void courseApplication() {
        Student student = ui.getStudent(studentList);
        UI.nextSlide();
        if (student == null) {
            UI.message("Student not found.");
            return;
        }
        if (!getEnrolledCourses(student.getStudentId()).isEmpty()) {
            UI.message("Student already registered for courses, any addition are not allowed.");
            return;
        }
        DoublyLinkedList<Course> courses = getProgrammeCourses(student.getChosenProgramme());
        DoublyLinkedList<String> selectedCourses = selectCourse(student, courses);
        if (selectedCourses == null) {
            UI.message("Student course registration cancelled.");
            return;
        }
        for (String selected : selectedCourses) {
            for (Course c : courses) {
                if (selected.equals(withType(c))) {
                    studentCourseList.add(newEnrolment(student, c));
                }
            }
        }
    }

    private static StudentCourseAssociation newEnrolment(Student student, Course course) {
        return new StudentCourseAssociation(
                student.getStudentId(), course.getCourseCode(), typeOf(course), course.getPrice());
    }

    /**
     * The courses of a programme, from the programme's own faculty: both
     * faculties can use the same code. Each code is there once.
     */
    private DoublyLinkedList<Course> getProgrammeCourses(String programmeId) {
        DoublyLinkedList<Course> courses = new DoublyLinkedList<>();
        DoublyLinkedList<String> codes = new DoublyLinkedList<>();
        for (Faculty faculty : facultyList) {
            for (ProgrammeCourseAssociation e : faculty.getProgrammeCourseList()) {
                if (!e.getProgrammeId().equals(programmeId)) {
                    continue;
                }
                for (Course c : faculty.getCourseList()) {
                    if (c.getCourseCode().equals(e.getCourseCode()) && !codes.contains(c.getCourseCode())) {
                        courses.add(c);
                        codes.add(c.getCourseCode());
                    }
                }
            }
        }
        return courses;
    }

    private static String typeOf(Course course) {
        return course.getCourseType().trim().toLowerCase();
    }

    /** A course as it stands in the list of selected courses. */
    private static String withType(Course course) {
        return course.getCourseCode() + " " + typeOf(course);
    }

    private DoublyLinkedList<String> selectCourse(Student student, DoublyLinkedList<Course> courses) {
        double fee = 0;
        DoublyLinkedList<String> mainCourses = new DoublyLinkedList<>();
        DoublyLinkedList<String> electiveCourses = new DoublyLinkedList<>();
        DoublyLinkedList<String> selectedCourses = new DoublyLinkedList<>();
        for (Course c : courses) {
            if (typeOf(c).equals("main")) {
                mainCourses.add(c.getCourseCode());
                selectedCourses.add(withType(c));
                fee += c.getPrice();
            } else if (typeOf(c).equals("elective")) {
                electiveCourses.add(c.getCourseCode());
            }
        }

        ui.showApplicableCourses(student, mainCourses, electiveCourses, fee);

        if (!electiveCourses.isEmpty()) {
            int numCourses;
            do {
                numCourses = ui.getNumberOfECourses(electiveCourses);
            } while (numCourses <= 0 || numCourses > electiveCourses.size());

            for (int i = 0; i < numCourses; i++) {
                ui.selectECourses(electiveCourses, selectedCourses);
            }
            for (Course c : courses) {
                if (typeOf(c).equals("elective") && selectedCourses.contains(withType(c))) {
                    fee += c.getPrice();
                }
            }
        }

        UI.nextSlide();
        if (selectedCourses.isEmpty()) {
            return null;
        }
        if (ui.showSelectedCourses(student, selectedCourses, fee)) {
            setFee(student, fee, Dates.today().plusWeeks(2));
            return selectedCourses;
        }
        return null;
    }

    private void removeStudentCourse() {
        Student student = ui.getStudent(studentList);
        UI.nextSlide();
        if (student == null) {
            UI.message("Student not found.");
            return;
        }
        if (student.getTuitionFeeStatus() && student.getTuitionFee() > 0) {
            UI.message("Student paid tuition fee any modification are not allowed.");
            return;
        }
        DoublyLinkedList<StudentCourseAssociation> enrolledCourses = getEnrolledCourses(student.getStudentId());
        if (enrolledCourses.isEmpty()) {
            UI.message("No courses to remove.");
            return;
        }

        ui.displayEnrolledCourses(enrolledCourses);
        String option = ui.selectCoursesToRemove(enrolledCourses);
        UI.nextSlide();
        if (option == null) {
            UI.message("Invalid option, no courses removed.");
            return;
        }
        DoublyLinkedList<String> coursesToRemove = new DoublyLinkedList<>();
        if (option.equals("0")) {
            for (StudentCourseAssociation e : enrolledCourses) {
                coursesToRemove.add(e.getCourseCode());
            }
        } else {
            coursesToRemove.add(option);
        }

        ui.displayCoursesToRemove(student.getStudentId(), coursesToRemove);
        if (!ui.confirmRemoval()) {
            UI.message("Removal cancelled. No courses removed.");
            return;
        }
        removeCoursesFromStudent(student, coursesToRemove);
        UI.message("Courses removed successfully.");
    }

    private DoublyLinkedList<StudentCourseAssociation> getEnrolledCourses(String studentId) {
        DoublyLinkedList<StudentCourseAssociation> enrolledCourses = new DoublyLinkedList<>();
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getStudentId().equals(studentId)) {
                enrolledCourses.add(e);
            }
        }
        return enrolledCourses;
    }

    private void removeCoursesFromStudent(Student student, DoublyLinkedList<String> coursesToRemove) {
        for (StudentCourseAssociation e : getEnrolledCourses(student.getStudentId())) {
            if (coursesToRemove.contains(e.getCourseCode())) {
                e.setRemovedDate(Dates.today());
                studentCourseHistory.add(e);
            }
        }

        // A data file can hold a code twice for one student.
        for (int i = 0; i < studentCourseList.size(); i++) {
            if (studentCourseList.get(i).getRemovedDate() != null) {
                studentCourseList.remove(i);
                i--;
            }
        }

        // Summed again: subtracting prices would leave rounding errors.
        double fee = 0;
        for (StudentCourseAssociation e : getEnrolledCourses(student.getStudentId())) {
            fee += e.getPrice();
        }
        // Dropping a course gives no extra time to pay.
        setFee(student, fee, student.getTuitionFeeDueDate());
    }

    /** A fee that is still to pay. Nothing to pay, as with free courses only, counts as paid. */
    private static void setFee(Student student, double fee, LocalDate dueDate) {
        student.setTuitionFee(fee);
        student.setTuitionFeeStatus(fee == 0);
        student.setTuitionFeeDueDate(fee == 0 ? null : dueDate);
    }

    private void searchStudentCourse() {
        Student student = ui.getStudent(studentList);
        UI.nextSlide();
        if (student == null) {
            UI.message("Student not found.");
            return;
        }
        DoublyLinkedList<StudentCourseAssociation> enrolledCourses = getEnrolledCourses(student.getStudentId());
        if (enrolledCourses.isEmpty()) {
            UI.message("No registered courses found for student ID: " + student.getStudentId());
            return;
        }
        ui.displayRegisteredCourses(student, enrolledCourses);
        UI.pressToCont();
    }

    private void listStudentCourse() {
        UI.nextSlide();
        Filter filter = ui.getFilter();
        DoublyLinkedList<Student> students = passProgrammeFilter(filter.getProgrammeFilter());
        students = passTuitionFeeFilter(students, filter.getMinFeeFilter(), filter.getMaxFeeFilter());
        students = passPaymentStatusFilter(students, filter.getPaymentStatusFilter());
        DoublyLinkedList<String> courseCodes = passCourseFilter(filter.getCourseFilter());
        DoublyLinkedList<StudentCourseAssociation> enrolments = generateFilter(students, courseCodes);

        UI.nextSlide();
        if (enrolments.isEmpty()) {
            UI.message("Nothing filter out.");
        } else {
            DoublyLinkedList<String> prices = new DoublyLinkedList<>();
            for (String code : courseCodes) {
                prices.add(priceNow(courseList, code));
            }
            ui.displayFilterStudent(enrolments, students, courseCodes, prices);
        }
    }

    /** The price of a course, or "-" for one that is not there any more. */
    static String priceNow(DoublyLinkedList<Course> courseList, String courseCode) {
        for (Course c : courseList) {
            if (c.getCourseCode().equals(courseCode)) {
                return String.format("%.2f", c.getPrice());
            }
        }
        return "-";
    }

    /** The students of these programmes, or all students when there are none. */
    private DoublyLinkedList<Student> passProgrammeFilter(DoublyLinkedList<String> programmeFilter) {
        if (programmeFilter.isEmpty()) {
            return studentList;
        }
        DoublyLinkedList<Student> result = new DoublyLinkedList<>();
        Set<Student> found = new HashSet<>();
        for (String programmeId : programmeFilter) {
            for (Student s : studentList) {
                if (s.getChosenProgramme().equals(programmeId) && found.add(s)) {
                    result.add(s);
                }
            }
        }
        return result;
    }

    /** The students with a fee from the minimum to the maximum. 0 is no limit. */
    private DoublyLinkedList<Student> passTuitionFeeFilter(DoublyLinkedList<Student> filterStudent,
            double minFeeFilter, double maxFeeFilter) {
        DoublyLinkedList<Student> result = new DoublyLinkedList<>();
        for (Student s : filterStudent) {
            if (minFeeFilter > 0 && s.getTuitionFee() < minFeeFilter) {
                continue;
            }
            if (maxFeeFilter > 0 && s.getTuitionFee() > maxFeeFilter) {
                continue;
            }
            result.add(s);
        }
        return result;
    }

    /** The students who paid for "1", those who did not for "2", and all for anything else. */
    private DoublyLinkedList<Student> passPaymentStatusFilter(DoublyLinkedList<Student> filterStudent,
            String paymentStatusFilter) {
        DoublyLinkedList<Student> result = new DoublyLinkedList<>();
        for (Student s : filterStudent) {
            if (paymentStatusFilter.equals("1") && !s.getTuitionFeeStatus()) {
                continue;
            }
            if (paymentStatusFilter.equals("2") && s.getTuitionFeeStatus()) {
                continue;
            }
            result.add(s);
        }
        return result;
    }

    /** The codes in the filter that a course or an enrolment has, each once. */
    private DoublyLinkedList<String> passCourseFilter(DoublyLinkedList<String> courseFilter) {
        DoublyLinkedList<String> codes = new DoublyLinkedList<>();
        for (String f : courseFilter) {
            for (Course c : courseList) {
                if (f.toUpperCase().equals(c.getCourseCode().toUpperCase()) && !codes.contains(c.getCourseCode())) {
                    codes.add(c.getCourseCode());
                }
            }
            // A removed course can still have students enrolled in it.
            for (StudentCourseAssociation e : studentCourseList) {
                if (f.equalsIgnoreCase(e.getCourseCode()) && !codes.contains(e.getCourseCode())) {
                    codes.add(e.getCourseCode());
                }
            }
        }
        return codes;
    }

    /** The enrolments of these students in these courses. */
    private DoublyLinkedList<StudentCourseAssociation> generateFilter(DoublyLinkedList<Student> students,
            DoublyLinkedList<String> courseCodes) {
        DoublyLinkedList<StudentCourseAssociation> enrolments = new DoublyLinkedList<>();
        Set<String> studentIds = new HashSet<>();
        for (Student s : students) {
            studentIds.add(s.getStudentId());
        }
        for (StudentCourseAssociation e : studentCourseList) {
            if (courseCodes.contains(e.getCourseCode()) && studentIds.contains(e.getStudentId())) {
                enrolments.add(e);
            }
        }
        return enrolments;
    }

    private void courseRegistrationHistory() {
        if (studentCourseHistory.isEmpty()) {
            UI.message("No student course history in the system.");
            return;
        }
        ui.showStudentCourseHistory(studentCourseHistory);
    }
}
