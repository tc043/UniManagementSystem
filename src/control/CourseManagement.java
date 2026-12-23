package control;

import adt.DoublyLinkedList;
import boundary.CourseManagementUI;
import entity.Course;
import entity.Faculty;
import entity.Programme;
import entity.ProgrammeCourseAssociation;
import utility.Input;
import utility.UI;

public class CourseManagement {

    private static final CourseManagementUI ui = new CourseManagementUI();
    private final DoublyLinkedList<Course> courseList;
    private final DoublyLinkedList<String> courseMaterialList;
    private final Faculty faculty;
    private static final String[] MATERIAL_OPTIONS = {"Lecture Notes", "Lecture Slides",
        "Tutorial Slides", "Tutorial Questions", "Practical Notes", "Practical Questions"};
    private static final double MAX_PRICE = 100000;
    private static final String PRICE_LIMITS = "Price must be a number from 0 to 100000.";
    private final CodeReferences references;

    public CourseManagement(Faculty faculty, CodeReferences references) {
        this.references = references;
        this.faculty = faculty;
        this.courseList = faculty.getCourseList();
        this.courseMaterialList = faculty.getCourseMaterialList();
    }

    public void run() {
        boolean exit = false;
        while (!exit) {
            switch (ui.courseMenu()) {
                case 1 ->
                    addCourse();
                case 2 ->
                    removeCourse();
                case 3 ->
                    courseEdit();
                case 4 ->
                    courseMaterial();
                case 5 ->
                    displayCourseListDetails();
                case 6 -> {
                    displayCourseTakenByProgramme();
                }
                case 7 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    private void addCourse() {
        String courseCode;
        boolean validCourseCodeFormat;

        do {
            UI.nextSlide();
            System.out.println("Enter Course Code (Format: XXXX1234): ");
            courseCode = Input.nextLine().toUpperCase();
            validCourseCodeFormat = courseCode.matches("[A-Z]{4}\\d{4}");
            if (!validCourseCodeFormat) {
                UI.message("Course Code must be in the format of 4 letters with 4 digits without spaces.");
            }
        } while (!validCourseCodeFormat);

        if (findCourse(courseCode) != null) {
            UI.message("Course Code '" + courseCode + "' already exists.");
            return;
        }
        if (references.isCourseElsewhere(faculty, courseCode)) {
            UI.message("Course Code '" + courseCode + "' already exists in another faculty.");
            return;
        }

        String courseName;
        do {
            System.out.println("Enter Course Name: ");
            courseName = Input.nextLine().trim().toUpperCase();
            if (courseName.isEmpty()) {
                UI.message("Course Name cannot be empty.");
            }
        } while (courseName.isEmpty());

        String courseType;
        do {
            System.out.println("Enter Course Type (Main, Elective, Repeat): ");
            courseType = Input.nextLine().toUpperCase();
            if (!courseType.equals("MAIN") && !courseType.equals("ELECTIVE") && !courseType.equals("REPEAT")) {
                UI.message("Course Type must be either 'Main' or 'Elective'or 'Repeat'.");
            }
        } while (!courseType.equals("MAIN") && !courseType.equals("ELECTIVE") && !courseType.equals("REPEAT"));

        double price;
        while (true) {
            System.out.println("Enter Price(RM): ");
            price = parsePrice(Input.nextLine());
            if (price >= 0) {
                break;
            }
            UI.message(PRICE_LIMITS);
        }

        int creditHour;
        while (true) {
            System.out.println("Enter Credit Hour(s): ");
            creditHour = parseCreditHour(Input.nextLine());
            if (creditHour > 0) {
                break;
            }
            UI.message("Credit Hours must be a whole number, 1 or more.");
        }

        Course newCourse = new Course(courseCode, courseName, courseType, price, creditHour);

        UI.nextSlide();
        if (UI.yesOrNo("Are you sure you want to save this course?")) {
            courseList.add(newCourse);
            UI.message("Course added to list.");
        } else {
            UI.message("Course not saved.");
        }
    }

    private void removeCourse() {
        if (courseList.isEmpty()) {
            displayCourseList();
            return;
        }

        boolean canRemove = false;
        for (Course course : courseList) {
            canRemove |= references.countStudents(faculty, course.getCourseCode()) == 0;
        }
        if (!canRemove) {
            UI.message("No course can be removed: they all have students.");
            return;
        }

        UI.nextSlide();
        displayCourseList();

        System.out.println("Enter the Course Code to remove:");
        String courseIdToRemove = Input.nextLine().toUpperCase();

        int courseIndexToRemove = -1;
        for (int i = 0; i < courseList.size(); i++) {
            if (courseList.get(i).getCourseCode().equals(courseIdToRemove)) {
                courseIndexToRemove = i;
                break;
            }
        }

        if (courseIndexToRemove == -1) {
            System.out.println("Message: Course with Code " + courseIdToRemove + " not found!");
            return;
        }

        int students = references.countStudents(faculty, courseIdToRemove);
        if (students > 0) {
            UI.message("Course '" + courseIdToRemove + "' cannot be removed: it has " + students + " student(s).");
            return;
        }

        Course courseToRemove = courseList.get(courseIndexToRemove);
        int assignments = references.countAssignments(faculty, courseIdToRemove);
        UI.nextSlide();
        if (assignments > 0) {
            UI.message("Its " + assignments + " assignment(s) to tutors and tutorial groups will go too.");
        }
        if (UI.yesOrNo("Are you sure you want to remove the course "
                + courseToRemove.getCourseCode() + " - " + courseToRemove.getCourseName() + "?")) {
            courseList.remove(courseIndexToRemove);
            for (int i = 0; i < faculty.getProgrammeCourseList().size(); i++) {
                ProgrammeCourseAssociation association = faculty.getProgrammeCourseList().get(i);
                if (association.getCourseCode().equals(courseIdToRemove)) {
                    faculty.getProgrammeCourseList().remove(i);
                    i--;
                }
            }
            for (int i = 0; i < courseMaterialList.size(); i++) {
                if (courseMaterialList.get(i).startsWith(courseIdToRemove + ":")) {
                    courseMaterialList.remove(i);
                    i--;
                }
            }

            if (assignments > 0) {
                references.removeAssignments(faculty, courseIdToRemove);
            }

            UI.message("Course removed successfully.");
        } else {
            UI.message("Removal cancelled.");
        }
    }

    private void courseEdit() {
        if (courseList.isEmpty()) {
            displayCourseList();
            return;
        }

        displayCourseList();

        System.out.print("Enter the Course Code of the course to edit: ");
        String courseCodeToEdit = Input.nextLine().toUpperCase();

        Course courseToEdit = findCourse(courseCodeToEdit);
        if (courseToEdit == null) {
            System.out.println("Message: Course Code with " + courseCodeToEdit + " not found!");
            return;
        }

        System.out.println("Editing course: " + courseToEdit.getCourseCode() + " - " + courseToEdit.getCourseName());

        String newCourseCode;
        boolean validCourseIdFormat;
        do {
            System.out.print("Enter new course code (current: " + courseToEdit.getCourseCode() + "): ");
            newCourseCode = Input.nextLine().trim().toUpperCase();
            validCourseIdFormat = newCourseCode.matches("[A-Z]{4}\\d{4}");
            if (!validCourseIdFormat) {
                UI.message("Course Code must be in the format of 4 letters followed by 4 digits without spaces. \n");
            } else if (newCourseCode.equals(courseCodeToEdit)) {
                break;
            } else if (findCourse(newCourseCode) != null) {
                UI.message("Course ID '" + newCourseCode + "' already exists.");
                validCourseIdFormat = false;
            } else if (references.isCourseElsewhere(faculty, newCourseCode)) {
                UI.message("Course ID '" + newCourseCode + "' already exists in another faculty.");
                validCourseIdFormat = false;
            }
        } while (!validCourseIdFormat);

        String newCourseName;
        do {
            System.out.print("Enter new course name (current: " + courseToEdit.getCourseName() + "): ");
            newCourseName = Input.nextLine().trim().toUpperCase();
            if (newCourseName.isEmpty()) {
                UI.message("Course Name cannot be empty.\n");
            }
        } while (newCourseName.isEmpty());

        String newCourseType;
        do {
            System.out.print("Enter new course type (current: " + courseToEdit.getCourseType() + "): ");
            newCourseType = Input.nextLine().toUpperCase();
            if (!newCourseType.equals("MAIN") && !newCourseType.equals("ELECTIVE") && !newCourseType.equals("REPEAT")) {
                UI.message("Course Type must be either 'Main' or 'Elective' or 'Repeat'.\n");
            }
        } while (!newCourseType.equals("MAIN") && !newCourseType.equals("ELECTIVE") && !newCourseType.equals("REPEAT"));

        double newPrice;
        while (true) {
            System.out.print("Enter new fee (current: " + courseToEdit.getPrice() + "): ");
            newPrice = parsePrice(Input.nextLine());
            if (newPrice >= 0) {
                break;
            }
            UI.message(PRICE_LIMITS + "\n");
        }

        int newCreditHour;
        while (true) {
            System.out.print("Enter new credit hour (current: " + courseToEdit.getCreditHour() + "): ");
            newCreditHour = parseCreditHour(Input.nextLine());
            if (newCreditHour > 0) {
                break;
            }
            UI.message("Credit Hours must be a whole number, 1 or more.\n");
        }

        UI.nextSlide();
        if (UI.yesOrNo("Are you sure you want to save changes?")) {
            courseToEdit.setCourseCode(newCourseCode);
            courseToEdit.setCourseName(newCourseName);
            courseToEdit.setCourseType(newCourseType);
            courseToEdit.setPrice(newPrice);
            courseToEdit.setCreditHour(newCreditHour);
            for (ProgrammeCourseAssociation association : faculty.getProgrammeCourseList()) {
                if (association.getCourseCode().equals(courseCodeToEdit)) {
                    association.setCourseCode(newCourseCode);
                    association.setCourseType(newCourseType);
                }
            }
            for (int i = 0; i < courseMaterialList.size(); i++) {
                String material = courseMaterialList.get(i);
                if (material.startsWith(courseCodeToEdit + ":")) {
                    courseMaterialList.set(i, newCourseCode + material.substring(courseCodeToEdit.length()));
                }
            }
            int staying = references.renameCourse(faculty, courseCodeToEdit, newCourseCode);

            UI.message("Course details updated successfully.");
            if (staying > 0) {
                UI.message(staying + " tutor(s) stay with the other faculty's course '" + courseCodeToEdit + "'.");
            }
        } else {
            UI.message("Changes discarded.");
        }
    }

    /** The course with this code, or null. */
    private Course findCourse(String courseCode) {
        for (Course course : courseList) {
            if (course.getCourseCode().equals(courseCode)) {
                return course;
            }
        }
        return null;
    }

    /** A price from 0 to the highest one, or -1 for anything else. */
    private static double parsePrice(String input) {
        try {
            double price = Double.parseDouble(input);
            // abs turns -0.0 into 0.0.
            return price >= 0 && price <= MAX_PRICE ? Math.abs(price) : -1;
        } catch (NumberFormatException e) {
            return -1;
        }
    }

    /** A credit hour count of 1 or more, or -1 for anything else. */
    private static int parseCreditHour(String input) {
        try {
            int creditHour = Integer.parseInt(input);
            return creditHour > 0 ? creditHour : -1;
        } catch (NumberFormatException e) {
            return -1;
        }
    }

    public void courseMaterial() {
        boolean exit = false;
        while (!exit) {
            switch (ui.courseMaterialMenu()) {
                case 1 ->
                    addCourseMaterial();
                case 2 ->
                    removeCourseMaterial();
                case 3 ->
                    displayCourseListMaterial();
                case 4 ->
                    courseMaterialSummaryReport();

                case 5 ->
                    exit = true;
            }
        }
        UI.exit();
    }

    public void addCourseMaterial() {
        if (courseList.isEmpty()) {
            displayCourseList();
            return;
        }

        displayCourseList();

        System.out.println("Enter the Course Code to add materials:");
        String courseId = Input.nextLine().toUpperCase();

        Course selectedCourse = findCourse(courseId);
        if (selectedCourse == null) {
            UI.message("Course not found.");
            return;
        }

        UI.nextSlide();
        System.out.println("Choose materials to add ('done' to finish):");
        for (int i = 0; i < MATERIAL_OPTIONS.length; i++) {
            System.out.println((i + 1) + ". " + MATERIAL_OPTIONS[i]);
        }

        while (true) {
            System.out.println("Enter the number of the material to add:");
            String input = Input.nextLine().toUpperCase();
            if ("DONE".equalsIgnoreCase(input)) {
                break;
            }

            int materialIndex;
            try {
                materialIndex = Integer.parseInt(input);
            } catch (NumberFormatException e) {
                UI.message("Invalid input. Please enter a number or 'done' to finish.\n");
                continue;
            }

            if (materialIndex < 1 || materialIndex > MATERIAL_OPTIONS.length) {
                UI.message("Invalid input. Please enter a valid number.\n");
                continue;
            }

            String material = MATERIAL_OPTIONS[materialIndex - 1];

            if (courseMaterialList.contains(selectedCourse.getCourseCode() + ":" + material)) {
                UI.message("Material '" + material + "' has already been added to the course.\n");
                continue;
            }

            courseMaterialList.add(selectedCourse.getCourseCode() + ":" + material);
            UI.message("Material '" + material + "' added to course '" + selectedCourse.getCourseCode() + "'.\n");
            UI.nextSlide();
        }
        UI.message("Materials added successfully.");
    }

    public void removeCourseMaterial() {
        if (courseMaterialList.isEmpty()) {
            UI.nextSlide();
            UI.message("No material added to any course yet.");
            UI.exit();
            return;
        }

        displayCourseList();

        System.out.println("Enter the Course ID to remove materials from:");
        String courseId = Input.nextLine().toUpperCase();
        boolean found = false;

        DoublyLinkedList<Integer> toRemoveIndices = new DoublyLinkedList<>();

        for (int i = 0; i < courseMaterialList.size(); i++) {
            String material = courseMaterialList.get(i);
            if (material.startsWith(courseId + ":")) {
                toRemoveIndices.add(i);
                System.out.println(toRemoveIndices.size() + ". " + material.substring(material.indexOf(":") + 1));
                found = true;
            }
        }
        if (!found) {
            UI.message("No materials found for the given course ID.\n");
            return;
        }

        System.out.println("Enter the number of the material to remove (or type 'cancel' to exit):");
        String input = Input.nextLine().toUpperCase();
        if ("CANCEL".equalsIgnoreCase(input)) {
            UI.message("Removal cancelled.");
            return;
        }

        int materialIndex;
        try {
            materialIndex = Integer.parseInt(input);
        } catch (NumberFormatException e) {
            UI.message("Invalid input. Please enter a number or 'cancel' to exit.\n");
            return;
        }

        if (materialIndex < 1 || materialIndex > toRemoveIndices.size()) {
            UI.message("Invalid input. Please enter a valid number.\n");
            return;
        }

        courseMaterialList.remove((int) toRemoveIndices.get(materialIndex - 1));

        UI.message("Material removed successfully.");
    }

    private void displayCourseListMaterial() {
        if (courseMaterialList.isEmpty()) {
            UI.nextSlide();
            UI.message("No material added to any course yet.");
            UI.exit();
            return;
        }

        UI.nextSlide();
        UI.title("Course List with Materials");
        for (Course course : courseList) {
            System.out.println("Course ID        : " + course.getCourseCode());
            System.out.println("Course Name      : " + course.getCourseName());
            System.out.println("Course Materials");
            DoublyLinkedList<String> materials = materialsOf(course);
            for (String material : materials) {
                System.out.println("- " + material);
            }
            if (materials.isEmpty()) {
                System.out.println("- No materials found for this course ");
            }
            System.out.println("-------------------------------------------------\n");
        }
    }

    private DoublyLinkedList<String> materialsOf(Course course) {
        DoublyLinkedList<String> materials = new DoublyLinkedList<>();
        for (String material : courseMaterialList) {
            if (material.startsWith(course.getCourseCode() + ":")) {
                materials.add(material.substring(material.indexOf(":") + 1));
            }
        }
        return materials;
    }

    private void displayCourseListDetails() {
        if (courseList.isEmpty()) {
            UI.nextSlide();
            UI.message("No courses added.");
            UI.exit();
            return;
        }

        UI.title("Current semester available courses");
        for (Course course : courseList) {
            System.out.println("Course Code  : " + course.getCourseCode() + "\nName         : " + course.getCourseName()
                    + "\nCourse Type  : " + course.getCourseType() + "\nCourse Fee   : RM" + course.getPrice()
                    + "\nCredit Hours : " + course.getCreditHour() + "\n");
        }
        UI.pressToCont();
    }

    public void displayCourseTakenByProgramme() {
        DoublyLinkedList<Programme> programmes = faculty.getProgrammeList();
        if (programmes.isEmpty()) {
            UI.nextSlide();
            System.out.println("No programmes available.");
            UI.exit();
            return;
        }

        if (faculty.getProgrammeCourseList().isEmpty()) {
            UI.nextSlide();
            System.out.println("Programme hasn't added any course.");
            UI.exit();
            return;
        }
        System.out.println("------------------------------------------------------------------");
        System.out.println("Faculty: " + faculty.getFacultyName());
        System.out.println("------------------------------------------------------------------");
        for (Programme programme : programmes) {
            System.out.println("Programme ID   : " + programme.getProgrammeId()
                    + "\nProgramme Name : " + programme.getProgrammeName());
            displayCoursesOf(programme);
            UI.nextSlide();
        }
        UI.pressToCont();
    }

    private void displayCoursesOf(Programme programme) {
        boolean programmeHasCourses = false;
        for (ProgrammeCourseAssociation association : faculty.getProgrammeCourseList()) {
            if (!association.getProgrammeId().equals(programme.getProgrammeId())) {
                continue;
            }
            Course course = findCourse(association.getCourseCode());
            if (course == null) {
                System.out.println("    - Course with code " + association.getCourseCode() + " not found.");
                continue;
            }
            if (!programmeHasCourses) {
                System.out.println(" == Courses for this Programme == ");
                programmeHasCourses = true;
            }
            System.out.println("");
            System.out.println("    - Course Code : " + course.getCourseCode()
                    + "\n    - Name        : " + course.getCourseName()
                    + "\n    - Course Type : " + association.getCourseType());
        }
        if (!programmeHasCourses) {
            System.out.println("  No courses found for this programme.");
        }
    }

    private void displayCourseList() {
        if (courseList.isEmpty()) {
            UI.nextSlide();
            UI.message("No courses added.");
            UI.exit();
            return;
        }
        UI.nextSlide();
        UI.title("Course List");
        System.out.println("Course Code         Course Name");
        System.out.println("--------------------------------------------------------");
        for (Course course : courseList) {
            System.out.println(course.getCourseCode() + "            " + course.getCourseName());
        }
        UI.nextSlide();
    }

    private int countMaterial(String material) {
        int count = 0;
        for (String entry : courseMaterialList) {
            if (entry.endsWith(":" + material)) {
                count++;
            }
        }
        return count;
    }

    public void courseMaterialSummaryReport() {
        UI.nextSlide();
        UI.title("Course Material Summary Report");

        int totalMaterials = courseMaterialList.size();
        System.out.println("Total number of course materials assigned: " + totalMaterials);
        System.out.println("-------------------------------------------------");

        UI.title("Course Material Details");
        System.out.println("- Lecture Notes       : " + countMaterial("Lecture Notes"));
        System.out.println("- Lecture Slides      : " + countMaterial("Lecture Slides"));
        System.out.println("- Tutorial Slides     : " + countMaterial("Tutorial Slides"));
        System.out.println("- Tutorial Questions  : " + countMaterial("Tutorial Questions"));
        System.out.println("- Practical Notes     : " + countMaterial("Practical Notes"));
        System.out.println("- Practical Questions : " + countMaterial("Practical Questions"));
        System.out.println("\n");

        if (courseMaterialList.isEmpty()) {
            UI.message("No course materials added.");
            return;
        }

        int coursesWithMaterials = 0;
        UI.title("Course's Course Material Details");
        for (Course course : courseList) {
            System.out.println("Course ID: " + course.getCourseCode());
            System.out.println("Course Name: " + course.getCourseName());
            System.out.println("Materials:");

            DoublyLinkedList<String> materials = materialsOf(course);
            if (materials.isEmpty()) {
                System.out.println("- No materials have been added to this course yet!");
            } else {
                coursesWithMaterials++;
                for (String material : materials) {
                    System.out.println("- " + material);
                }
            }
            System.out.println("-------------------------------------------------\n");
        }
        System.out.println("\nCourses registered with materials: " + coursesWithMaterials + "/" + courseList.size());

        UI.nextSlide();
        UI.pressToCont();
    }
}
