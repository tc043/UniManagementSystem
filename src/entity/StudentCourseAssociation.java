package entity;

import java.time.LocalDate;
import utility.Dates;

public class StudentCourseAssociation implements Comparable<StudentCourseAssociation> {

    private String studentId;
    private String courseCode;
    private String courseType;
    private double price;
    private final LocalDate registerDate;
    private LocalDate removedDate;

    public StudentCourseAssociation(String studentId, String courseCode, String courseType, double price) {
        this(studentId, courseCode, courseType, price, Dates.today(), null);
    }

    /** An enrolment read back from the data file, with its dates as they were. */
    public StudentCourseAssociation(String studentId, String courseCode, String courseType, double price, LocalDate registerDate, LocalDate removedDate) {
        this.studentId = studentId;
        this.courseCode = courseCode;
        this.courseType = courseType;
        this.price = price;
        this.registerDate = registerDate;
        this.removedDate = removedDate;
    }

    public String getStudentId() {
        return studentId;
    }

    public String getCourseCode() {
        return courseCode;
    }

    public void setCourseCode(String courseCode) {
        this.courseCode = courseCode;
    }

    public String getCourseType() {
        return courseType;
    }

    public double getPrice() {
        return price;
    }

    public LocalDate getRegisterDate() {
        return registerDate;
    }

    public LocalDate getRemovedDate() {
        return removedDate;
    }

    public void setRemovedDate(LocalDate removedDate) {
        this.removedDate = removedDate;
    }

    @Override
    public int compareTo(StudentCourseAssociation o) {
        return this.registerDate.compareTo(o.registerDate);
    }

    @Override
    public String toString() {
        return String.format("| %-10s | %-15s | %-10s | %-10s | %-15s | %-15s |", studentId, courseCode, courseType, price, registerDate, removedDate);
    }

}
