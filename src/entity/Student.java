package entity;

import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.Objects;
import java.util.concurrent.atomic.AtomicInteger;
import utility.Dates;
import utility.UI;

public class Student extends Registrant {

    private static final AtomicInteger idGenerator = new AtomicInteger(0);
    private final String studentId;
    private final LocalDate admissionDate;
    private double tuitionFee;
    private boolean tuitionFeeStatus;
    private LocalDate tuitionFeeDueDate = null;

    // Constructor
    public Student(Registrant registrant) {
        super(registrant.getName(), registrant.getEmail(), registrant.getChosenProgramme(), registrant.getRegistrationDate(), registrant.getGender(), registrant.getHighSchoolResult(), registrant.getRegisFeeStatus());
        this.studentId = generateStudentId();
        this.admissionDate = Dates.today();
        this.tuitionFee = 0;
        this.tuitionFeeStatus = true;
    }

    /** A student read back from the data file, who has an ID already. */
    public Student(String studentId, Registrant person, LocalDate admissionDate, double tuitionFee, boolean tuitionFeeStatus, LocalDate tuitionFeeDueDate) {
        super(person.getName(), person.getEmail(), person.getChosenProgramme(), person.getRegistrationDate(), person.getGender(), person.getHighSchoolResult(), person.getRegistrationFee(), person.getRegisFeeStatus(), person.getRegisFeeDueDate());
        this.studentId = studentId;
        this.admissionDate = admissionDate;
        this.tuitionFee = tuitionFee;
        this.tuitionFeeStatus = tuitionFeeStatus;
        this.tuitionFeeDueDate = tuitionFeeDueDate;
    }

    private String generateStudentId() {
        int id = idGenerator.incrementAndGet();
        return "S" + String.format("%06d", id);
    }

    /** The number in the last ID given out. */
    public static int getLastNumber() {
        return idGenerator.get();
    }

    public static void setLastNumber(int lastNumber) {
        idGenerator.set(lastNumber);
    }

    // Getters and setters
    public String getStudentId() {
        return studentId;
    }

    public LocalDate getAdmissionDate() {
        return admissionDate;
    }

    public double getTuitionFee() {
        return tuitionFee;
    }

    public boolean getTuitionFeeStatus() {
        return tuitionFeeStatus;
    }

    public LocalDate getTuitionFeeDueDate() {
        return tuitionFeeDueDate;
    }

    public void setTuitionFee(double tuitionFee) {
        this.tuitionFee = tuitionFee;
    }

    public void setTuitionFeeStatus(boolean tuitionFeeStatus) {
        this.tuitionFeeStatus = tuitionFeeStatus;
    }

    public void setTuitionFeeDueDate(LocalDate tuitionFeeDueDate) {
        this.tuitionFeeDueDate = tuitionFeeDueDate;
    }

    @Override
    public int hashCode() {
        int hash = 7;
        return hash;
    }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) {
            return true;
        }
        if (obj == null) {
            return false;
        }
        if (getClass() != obj.getClass()) {
            return false;
        }
        final Student other = (Student) obj;
        return Objects.equals(this.studentId, other.studentId);
    }

    @Override
    public String toString() {
        return String.format("| %-20s | %-10s | %-10s | %-20s |", this.getName(), studentId, this.getChosenProgramme(), this.getRegistrationDate());
    }

    @Override
    public String details() {
        StringBuilder sb = new StringBuilder();
        sb.append("               [Student Information]\n");
        sb.append("|=================================================\\\n");
        sb.append(String.format("|%-25s: %-22s|\n", " Name", this.getName()));
        sb.append(String.format("|%-25s: %-22s|\n", " Email", UI.truncateString(this.getEmail(), 20)));
        sb.append(String.format("|%-25s: %-22s|\n", " Chosen Program", this.getChosenProgramme()));
        sb.append(String.format("|%-25s: %-22s|\n", " Registration Date", this.getRegistrationDate().format(DateTimeFormatter.ofPattern("dd-MM-yyyy"))));
        sb.append(String.format("|%-25s: %-22s|\n", " Gender", this.getGender()));
        sb.append(String.format("|%-25s: %-22s|\n", " High School Result", String.format("%.1f", this.getHighSchoolResult())));
        if (this.getRegisFeeStatus()) {
            sb.append(String.format("|%-25s: %-22s|\n", " Registration Fee Payment", "Paid"));
        } else {
            sb.append(String.format("|%-25s: %-22s|\n", " Registration Fee Payment", "Unpaid"));
        }
        sb.append(String.format("|%-25s: %-22s|\n", " Student ID", studentId));
        sb.append(String.format("|%-25s: $%-21s|\n", " Tuition Fee", String.format("%.2f", tuitionFee)));
        if (tuitionFeeStatus) {
            sb.append(String.format("|%-25s: %-22s|\n", " Tuition Fee Payment", "Paid"));
        } else {
            sb.append(String.format("|%-25s: %-22s|\n", " Tuition Fee Payment", "Unpaid"));
        }
        sb.append("\\=================================================|\n");
        return sb.toString();
    }
}
