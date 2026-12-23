package tester;

import control.UniSystem;
import dao.DataFile;
import utility.Menu;

/**
 *
 * @author Team
 */
public class Tester {

    /**
     * @param args the command line arguments
     */
    public static void main(String[] args) {
        DataFile dataFile = DataFile.open();
        // A menu is only shown between operations, so nothing half-done is saved.
        Menu.setBeforeEach(dataFile::save);
        new UniSystem(dataFile.getUniversity()).run();
        dataFile.showResult();
    }

}
