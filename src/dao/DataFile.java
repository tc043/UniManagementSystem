package dao;

import entity.University;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import utility.UI;

/**
 * Keeps the data between runs in a file. The environment variable UMS_DATA
 * names it; an empty name means that nothing is loaded or saved.
 */
public class DataFile {

    private static final String DEFAULT_NAME = "ums-data.txt";

    private final String name;
    private final University university;
    private String lastSaved;
    private boolean savedSomething = false;
    private boolean lastTryFailed = false;
    private boolean failureShown = false;

    private DataFile(String name, University university) {
        this.name = name;
        this.university = university;
        this.lastSaved = DataWriter.write(university);
    }

    /**
     * Loads the data, or takes the sample data if there is no file. Ends the
     * program if the file cannot be used.
     */
    public static DataFile open() {
        String name = System.getenv("UMS_DATA");
        if (name == null) {
            name = DEFAULT_NAME;
        }
        University university = name.isEmpty() ? null : load(name);
        if (university == null) {
            return new DataFile(name, SampleData.create());
        }
        UI.message("Loaded the data in " + name + ".");
        return new DataFile(name, university);
    }

    /** The data in the file, or null if there is no file. */
    private static University load(String name) {
        try {
            return DataReader.read(Files.readAllBytes(Path.of(name)));
        } catch (NoSuchFileException e) {
            return null;
        } catch (IOException | InvalidPathException e) {
            UI.message(name + " could not be read. Move it away to start with the sample data.");
        } catch (DataReader.DamagedException e) {
            UI.message("Line " + e.line + " of " + name
                    + " is damaged. Repair it, or move the file away to start with the sample data.");
        }
        System.exit(1);
        return null;
    }

    public University getUniversity() {
        return university;
    }

    /** Writes the file if the data has changed since it was last saved. */
    public void save() {
        if (name.isEmpty()) {
            return;
        }
        String text = DataWriter.write(university);
        if (text.equals(lastSaved)) {
            return;
        }
        lastTryFailed = !write(text);
        if (!lastTryFailed) {
            lastSaved = text;
            savedSomething = true;
        } else if (!failureShown) {
            failureShown = true;
            UI.message("Could not save to " + name + ".");
        }
    }

    /** Writes a second file and renames it, so a crash cannot leave half a file. */
    private boolean write(String text) {
        try {
            Path temporary = Path.of(name + ".tmp");
            try {
                Files.write(temporary, text.getBytes(StandardCharsets.UTF_8));
                Files.move(temporary, Path.of(name), StandardCopyOption.ATOMIC_MOVE);
                return true;
            } catch (IOException e) {
                // Only a file: delete would take an empty folder of that name too.
                if (Files.isRegularFile(temporary)) {
                    Files.delete(temporary);
                }
                return false;
            }
        } catch (IOException | InvalidPathException e) {
            return false;
        }
    }

    /** Says at the end of a session what became of the changes. */
    public void showResult() {
        if (lastTryFailed) {
            UI.message("Your changes are not saved.");
        } else if (savedSomething) {
            UI.message("Your changes are saved in " + name + ".");
        }
    }
}
