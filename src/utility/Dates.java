package utility;

import java.time.LocalDate;
import java.time.format.DateTimeParseException;
import java.util.regex.Pattern;

public final class Dates {

    private static final Pattern FORM = Pattern.compile("[0-9]{4}-[0-9]{2}-[0-9]{2}");

    private Dates() {
    }

    /** Today's date. The environment variable UMS_TODAY (yyyy-MM-dd) can set it. */
    public static LocalDate today() {
        LocalDate pinned = parse(System.getenv("UMS_TODAY"));
        return pinned != null ? pinned : LocalDate.now();
    }

    /** The date written as yyyy-MM-dd, or null if the text is anything else. */
    public static LocalDate parse(String text) {
        if (text == null || !FORM.matcher(text).matches()) {
            return null;
        }
        try {
            return LocalDate.parse(text);
        } catch (DateTimeParseException e) {
            // Not a real day, such as 2026-02-30.
            return null;
        }
    }
}
