package dao;

import entity.University;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.InvalidPathException;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.PosixFilePermission;
import java.util.Arrays;
import java.util.Set;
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
    /** What the file holds as far as this session knows, or null for no file. */
    private byte[] known;
    private boolean savedSomething = false;
    private boolean lastTryFailed = false;
    private boolean failureShown = false;
    private boolean conflictShown = false;

    private DataFile(String name, University university, byte[] known) {
        this.name = name;
        this.university = university;
        this.known = known;
        // DataReader has seen to it that writing the data gives the file again.
        this.lastSaved = known == null ? DataWriter.write(university) : new String(known, StandardCharsets.UTF_8);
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
        if (name.isEmpty()) {
            return new DataFile(name, SampleData.create(), null);
        }
        try {
            byte[] found = read(name);
            if (found == null) {
                return new DataFile(name, SampleData.create(), null);
            }
            DataFile dataFile = new DataFile(name, DataReader.read(found), found);
            UI.message("Loaded the data in " + name + ".");
            // After the file was compared, so this counts as a change.
            int count = dataFile.university.clearPlaces();
            if (count > 0) {
                UI.message(count + " student(s) who are not on the roll left their tutorial group or waiting list.");
            }
            count = dataFile.university.clearHistory();
            if (count > 0) {
                UI.message(count + " student(s) were marked as placed, but are in no tutorial group or waiting list."
                        + " The mark is gone.");
            }
            return dataFile;
        } catch (IOException | InvalidPathException e) {
            UI.message(name + " could not be read. Move it away to start with the sample data.");
        } catch (DataReader.DamagedException e) {
            UI.message("Line " + e.line + " of " + name
                    + " is damaged. Repair it, or move the file away to start with the sample data.");
        }
        System.exit(1);
        return null;
    }

    /** The bytes of the file, or null if there is no file. */
    private static byte[] read(String name) throws IOException {
        try {
            return Files.readAllBytes(Path.of(name));
        } catch (NoSuchFileException e) {
            return null;
        }
    }

    public University getUniversity() {
        return university;
    }

    /**
     * Writes the file if the data has changed since it was last saved. A file
     * that another session has changed is left alone.
     */
    public void save() {
        if (name.isEmpty()) {
            return;
        }
        String text = DataWriter.write(university);
        if (text.equals(lastSaved)) {
            lastTryFailed = false;
            return;
        }
        lastTryFailed = true;
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        try {
            byte[] found = read(name);
            if (!Arrays.equals(found, bytes)) {
                if (found != null && !Arrays.equals(found, known)) {
                    if (!conflictShown) {
                        conflictShown = true;
                        UI.message(name + " was changed by another session."
                                + " It stays as it is, and your changes are not saved.");
                    }
                    return;
                }
                write(bytes, found != null);
            }
            known = bytes;
            lastSaved = text;
            lastTryFailed = false;
            savedSomething = true;
        } catch (IOException e) {
            if (!failureShown) {
                failureShown = true;
                UI.message("Could not save to " + name + ".");
            }
        }
    }

    /**
     * Writes a second file and renames it, so a crash cannot leave half a file.
     * A file that is there keeps its permissions, and a link stays a link.
     */
    private void write(byte[] bytes, boolean replace) throws IOException {
        Path file = Path.of(name);
        Path temporary = Path.of(name + ".tmp");
        Set<PosixFilePermission> permissions = null;
        if (replace) {
            file = file.toRealPath();
            temporary = Path.of(file + ".tmp");
            // Renaming would replace a write-protected file too.
            Files.newByteChannel(file, StandardOpenOption.WRITE).close();
            permissions = permissions(file);
        }
        try {
            try (OutputStream out = Files.newOutputStream(temporary)) {
                if (permissions != null) {
                    Files.setPosixFilePermissions(temporary, permissions);
                }
                out.write(bytes);
            }
            Files.move(temporary, file, StandardCopyOption.ATOMIC_MOVE);
        } catch (IOException e) {
            // Only a file: delete would take an empty folder of that name too.
            if (Files.isRegularFile(temporary)) {
                Files.delete(temporary);
            }
            throw e;
        }
    }

    /** The file's permissions, or null on a system such as Windows, which has none. */
    private static Set<PosixFilePermission> permissions(Path file) throws IOException {
        try {
            return Files.getPosixFilePermissions(file);
        } catch (UnsupportedOperationException e) {
            return null;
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
