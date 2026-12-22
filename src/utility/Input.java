package utility;

import java.util.Scanner;

/**
 * The only reader of System.in. A Scanner reads ahead into its own buffer, so
 * a second one would lose whatever the first had already taken.
 */
public final class Input {

    private static final Scanner SCANNER = new Scanner(System.in);

    private Input() {
    }

    /** The next line of input. Ends the program when there is none left. */
    public static String nextLine() {
        if (!SCANNER.hasNextLine()) {
            System.out.println("\nEnd of input.");
            System.exit(0);
        }
        return SCANNER.nextLine();
    }
}
