package entity;

import java.util.concurrent.atomic.AtomicInteger;
import utility.UI;

public class Tutor {
    private static final AtomicInteger idGenerator = new AtomicInteger(0);
    private final String tutorId;
    private String tutorName;
    private int tutorAge;
    private String gender; 
    private String educationLevel;

    /** The number in the last ID given out. */
    public static int getLastNumber() {
        return idGenerator.get();
    }

    public static void setLastNumber(int lastNumber) {
        idGenerator.set(lastNumber);
    }

    public String getEducationLevel() {
        return educationLevel;
    }

    public Tutor(String tutorName, int tutorAge, String gender, String educationLevel) {
        this(generateTutorId(), tutorName, tutorAge, gender, educationLevel);
    }

    /** A tutor read back from the data file, who has an ID already. */
    public Tutor(String tutorId, String tutorName, int tutorAge, String gender, String educationLevel) {
        this.tutorId = tutorId;
        this.tutorName = tutorName;
        this.tutorAge = tutorAge;
        this.gender = gender;
        this.educationLevel = educationLevel;
    }
    
    private static String generateTutorId() {
        int id = idGenerator.incrementAndGet();
        return "T" + String.format("%04d",id);
    }

    /** The details of someone who may become a tutor, and so has no ID yet. */
    public static String details(String tutorName, int tutorAge, String gender, String educationLevel) {
        StringBuilder sb = new StringBuilder();
        sb.append("                Tutor Information\n");
        sb.append("/-------------------------------------------------\\\n");
        sb.append(String.format("|%-25s: %-22s|\n", " Tutor Name", UI.truncateString(tutorName, 22)));
        sb.append(String.format("|%-25s: %-22s|\n", " Age", tutorAge));
        sb.append(String.format("|%-25s: %-22s|\n", " Gender", gender));
        sb.append(String.format("|%-25s: %-22s|\n", " Education Level", educationLevel));
        sb.append("\\-------------------------------------------------/\n");
        return sb.toString();
    }

    public String getTutorId() {
        return tutorId;
    }

    public String getTutorName() {
        return tutorName;
    }

    public int getTutorAge() {
        return tutorAge;
    }

    public String getGender() {
        return gender;
    }

}