package entity;

import java.util.concurrent.atomic.AtomicInteger;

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