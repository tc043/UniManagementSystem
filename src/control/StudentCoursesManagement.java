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
                case 1 ->
                    courseApplication();
                case 2 ->
                    removeStudentCourse();
                case 3 ->
                    searchStudentCourse();
                case 4 ->
                    listStudentCourse();
                case 5 ->
                    courseRegistrationHistory();
                case 6 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void courseApplication() {
        Student selectedStudent = ui.getStudent(studentList);
        UI.nextSlide();
        if (selectedStudent != null) {
            if (selectedStudent.getTuitionFee() == 0) {
                DoublyLinkedList<Course> courses = getProgrammeCourses(selectedStudent.getChosenProgramme());
                DoublyLinkedList<String> coursesApplied = selectCourse(selectedStudent, courses);
                if (coursesApplied != null) {
                    for (String s : coursesApplied) {
                        for (Course c : courses) {
                            if (s.equals(withType(c))) {
                                studentCourseList.add(
                                        new StudentCourseAssociation(
                                                selectedStudent.getStudentId(), c.getCourseCode(),
                                                typeOf(c), c.getPrice()));
                            }
                        }
                    }
                } else {
                    UI.message("Student course registration cancelled.");
                }
            } else {
                UI.message("Student already registered for courses, any addition are not allowed.");
            }
        } else {
            UI.message("Student not found.");
        }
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
                if (e.getProgrammeId().equals(programmeId)) {
                    for (Course c : faculty.getCourseList()) {
                        if (c.getCourseCode().equals(e.getCourseCode())
                                && !codes.contains(c.getCourseCode())) {
                            courses.add(c);
                            codes.add(c.getCourseCode());
                        }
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

        int numCourses;
        if (electiveCourses.size() > 0) {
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
        if (fee == 0) {
            return null;
        }
        if (ui.showSelectedCourses(student, selectedCourses, fee)) {
            student.setTuitionFee(fee);
            student.setTuitionFeeStatus(false);
            student.setTuitionFeeDueDate(Dates.today().plusWeeks(2));
            return selectedCourses;
        }
        return null;
    }

    private void removeStudentCourse() {
        Student student = ui.getStudent(studentList);
        UI.nextSlide();

        if (student != null) {
            if (!student.getTuitionFeeStatus()) {
                DoublyLinkedList<StudentCourseAssociation> enrolledCourses = 
                        getEnrolledCourses(student.getStudentId());
                if (!enrolledCourses.isEmpty()) {
                    ui.displayEnrolledCourses(enrolledCourses);
                    String option = ui.selectCoursesToRemove(enrolledCourses);
                    UI.nextSlide();
                    DoublyLinkedList<String> coursesToRemove = new DoublyLinkedList<>();
                    if ("0".equals(option)) {
                        for (StudentCourseAssociation course : enrolledCourses) {
                            coursesToRemove.add(course.getCourseCode());
                        }
                    } else if (option != null) {
                        for (StudentCourseAssociation e : enrolledCourses) {
                            if (e.getCourseCode().equals(option)) {
                                coursesToRemove.add(e.getCourseCode());
                                break;
                            }
                        }
                    } else {
                        UI.message("Invalid option, no courses removed.");
                        return;
                    }
                    ui.displayCoursesToRemove(student.getStudentId(), coursesToRemove);
                    if (ui.confirmRemoval()) {
                        removeCoursesFromStudent(student, coursesToRemove);
                        UI.message("Courses removed successfully.");
                    } else {
                        UI.message("Removal cancelled. No courses removed.");
                    }
                } else {
                    UI.message("No courses to remove.");
                }
            } else {
                UI.message("Student paid tuition fee any modification are not allowed.");
            }
        } else {
            UI.message("Student not found.");
        }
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
        double fee = student.getTuitionFee();
        LocalDate dueDate = Dates.today().plusWeeks(2);

        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getStudentId().equals(student.getStudentId())) {
                if (coursesToRemove.contains(e.getCourseCode())) {
                    fee -= e.getPrice();
                    e.setRemovedDate(Dates.today());
                    studentCourseHistory.add(e);
                }
            }
        }

        // A data file can hold a code twice for one student.
        for (int i = 0; i < studentCourseList.size(); i++) {
            if (studentCourseList.get(i).getRemovedDate() != null) {
                studentCourseList.remove(i);
                i--;
            }
        }

        boolean hasCourses = false;
        for (StudentCourseAssociation e : studentCourseList) {
            if (e.getStudentId().equals(student.getStudentId())) {
                hasCourses = true;
                break;
            }
        }
        if (!hasCourses) {
            fee = 0;
            dueDate = null;
            student.setTuitionFeeStatus(true);
        }

        student.setTuitionFee(fee);
        student.setTuitionFeeDueDate(dueDate);
    }

    private void searchStudentCourse() {
        Student student = ui.getStudent(studentList);
        UI.nextSlide();
        if (student != null) {
            DoublyLinkedList<StudentCourseAssociation> registeredCourses = 
                    getRegisteredCourses(student.getStudentId());
            if (!registeredCourses.isEmpty()) {
                ui.displayRegisteredCourses(student, registeredCourses);
                UI.pressToCont();
            } else {
                UI.message("No registered courses found for student ID: " + student.getStudentId());
            }
        } else {
            UI.message("Student not found.");
        }
    }

    private DoublyLinkedList<StudentCourseAssociation> getRegisteredCourses(String studentId) {
        DoublyLinkedList<StudentCourseAssociation> registeredCourses = new DoublyLinkedList<>();
        for (StudentCourseAssociation course : studentCourseList) {
            if (course.getStudentId().equals(studentId)) {
                registeredCourses.add(course);
            }
        }
        return registeredCourses;
    }

    private void listStudentCourse() {
        UI.nextSlide();
        DoublyLinkedList<Student> filterStudent;
        DoublyLinkedList<String> filterCourse;
        DoublyLinkedList<StudentCourseAssociation> filterStudentCourse;

        // let user input filter by 
        Filter filter = ui.getFilter();

        // programme (select one or many programme, or null then no filter on programme), 
        filterStudent = passProgrammeFilter(filter.getProgrammeFilter());

        // fee(larger than, smaller than, in between, or no filter on student tuition fee), 
        filterStudent = passTuitionFeeFilter(
                filterStudent, filter.getMinFeeFilter(), filter.getMaxFeeFilter());

        // payment status (paid, unpaid, no filter on payment status), 
        filterStudent = passPaymentStatusFilter(
                filterStudent, filter.getPaymentStatusFilter());

        // course (must choose one or many course to filter, cannot be not filter on course), 
        filterCourse = passCourseFilter(filter.getCourseFilter());
        filterStudentCourse = generateFilter(filterStudent, filterCourse);

        // then based on these criteria i display the result(student) to user
        UI.nextSlide();
        if (!filterStudentCourse.isEmpty()) {
            ui.displayFilterStudent(filterStudentCourse, filterStudent, filterCourse);
        } else {
            UI.message("Nothing filter out.");
        }

    }

    private DoublyLinkedList<Student> passProgrammeFilter(DoublyLinkedList<String> programmeFilter) {
        DoublyLinkedList<Student> filterStudent = new DoublyLinkedList<>();

        if (!programmeFilter.isEmpty()) {
            for (String p : programmeFilter) {
                for (Student s : studentList) {
                    if (s.getChosenProgramme().equals(p)
                            && !filterStudent.contains(s)) {
                        filterStudent.add(s);
                    }
                }
            }
        } else {
            for (Student s : studentList) {
                filterStudent.add(s);
            }
        }

        return filterStudent;
    }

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

    private DoublyLinkedList<String> passCourseFilter(DoublyLinkedList<String> courseFilter) {
        DoublyLinkedList<String> filterCourse = new DoublyLinkedList<>();
        if (courseFilter != null) {
            for (String f : courseFilter) {
                for (Course c : courseList) {
                    if (f.toUpperCase().equals(c.getCourseCode().toUpperCase())
                            && !filterCourse.contains(c.getCourseCode())) {
                        filterCourse.add(c.getCourseCode());
                    }
                }
                // A removed course can still have students enrolled in it.
                for (StudentCourseAssociation e : studentCourseList) {
                    if (f.equalsIgnoreCase(e.getCourseCode())
                            && !filterCourse.contains(e.getCourseCode())) {
                        filterCourse.add(e.getCourseCode());
                    }
                }
            }
        } else {
            for (Course c : courseList) {
                filterCourse.add(c.getCourseCode());
            }
        }
        return filterCourse;
    }

    private DoublyLinkedList<StudentCourseAssociation> generateFilter(DoublyLinkedList<Student> filterStudent, 
            DoublyLinkedList<String> filterCourse) {
        DoublyLinkedList<StudentCourseAssociation> filterStudentCourse = new DoublyLinkedList<>();
        for (StudentCourseAssociation e : studentCourseList) {
            for (int i = 0; i < filterStudent.size(); i++) {
                if (filterCourse.contains(e.getCourseCode())) {
                    if (e.getStudentId().equals(filterStudent.get(i).getStudentId())) {
                        filterStudentCourse.add(e);
                    }
                }
            }
        }
        return filterStudentCourse;
    }

    private void courseRegistrationHistory() {
        if (!studentCourseHistory.isEmpty()) {
            ui.showStudentCourseHistory(studentCourseHistory);
        } else {
            UI.message("No student course history in the system.");
        }
    }
}
