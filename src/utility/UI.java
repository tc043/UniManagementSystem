package utility;

public class UI {

    public static void title(String title) {
        System.out.println(":: " + title + " ::\n");
    }

    public static void nextSlide() {
        System.out.println("\n\n----------------------------------------------------------------------------------------------------------------------\n\n");
    }

    public static void exit() {
        message("Exit...\n");
    }

    public static String truncateString(String str, int maxLength) {
        if (str.length() > maxLength) {
            return str.substring(0, maxLength - 3) + "...";
        }
        return str;
    }

    public static boolean confirmUI(String s) {
        System.out.println(s);
        boolean confirmed = yesOrNo("Please confirm your action. Proceed?");
        if (confirmed) {
            message("Action Confirmed.\n");
        }
        return confirmed;
    }

    /** Asks until the answer is y or n. An empty line is a no. */
    public static boolean yesOrNo(String question) {
        while (true) {
            System.out.print(question + " (Y/N): ");
            switch (Input.nextLine().trim().toUpperCase()) {
                case "Y", "YES" -> {
                    return true;
                }
                case "N", "NO", "" -> {
                    return false;
                }
                default ->
                    message("Please answer y or n.");
            }
        }
    }

    public static void message(String s) {
        final String ANSI_BLUE = "\u001B[34m";
        final String ANSI_RESET = "\u001B[0m";
        System.out.print(ANSI_BLUE + "Message: " + s + ANSI_RESET + (s.endsWith("\n") ? "" : "\n"));
    }

    public static void pressToCont() {
        message("Press Enter to continue...");
        Input.nextLine();
    }
}
