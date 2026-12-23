package utility;

import adt.DoublyLinkedList;

public class Menu {
    private static Runnable beforeEach = () -> {
    };
    private final String title;
    private final DoublyLinkedList<String> options;

    public Menu(String title) {
        this.title = title;
        this.options = new DoublyLinkedList<>();
    }

    /** What to do each time a menu is about to be shown. */
    public static void setBeforeEach(Runnable action) {
        beforeEach = action;
    }

    public void add(String option) {
        options.add(option);
    }

    public int displayAndGetChoice() {
        beforeEach.run();
        int choice = 0;
        boolean validInput = false;

        while (!validInput) {
            UI.nextSlide();
            UI.title(title);
            StringBuilder leftColumn = new StringBuilder();
            StringBuilder rightColumn = new StringBuilder();

            // Populate left and right columns
            for (int i = 0; i < options.size(); i++) {
                String formattedOption = String.format("%2d. %s", (i + 1), options.get(i));
                if (i % 2 == 0) {
                    leftColumn.append(formattedOption).append("\n");
                } else {
                    rightColumn.append(formattedOption).append("\n");
                }
            }

            // Combine left and right columns
            String[] leftLines = leftColumn.toString().split("\n");
            String[] rightLines = rightColumn.toString().split("\n");

            for (int i = 0; i < Math.max(leftLines.length, rightLines.length); i++) {
                String left = (i < leftLines.length) ? leftLines[i] : "";
                String right = (i < rightLines.length) ? rightLines[i] : "";
                System.out.printf("%-50s%s\n", left, right);
            }

            System.out.print("\nEnter your option: ");

            try {
                choice = Integer.parseInt(Input.nextLine().trim());
                if (choice >= 1 && choice <= options.size()) {
                    validInput = true;
                } else {
                    UI.message("Invalid option, please enter a number between 1 and " + options.size() + ".");
                }
            } catch (NumberFormatException e) {
                UI.message("Invalid input, please enter a number.");
            }
        }

        return choice;
    }
}
