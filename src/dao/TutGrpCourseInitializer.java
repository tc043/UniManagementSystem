package dao;

import adt.DoublyLinkedList;
import entity.TutorialGrpCourseAssociation;

public class TutGrpCourseInitializer {

    public DoublyLinkedList<TutorialGrpCourseAssociation> initializeTutGrpCourse() {
        DoublyLinkedList<TutorialGrpCourseAssociation> tutorialGrpCourseList = new DoublyLinkedList<>();
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0001", "BACS1111", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0001", "BACS4444", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0002", "BACS3333", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0002", "BACS4444", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0003", "BAET1111", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0003", "BAET3333", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0004", "BAET2222", null));
        tutorialGrpCourseList.add(new TutorialGrpCourseAssociation("G0004", "BAET4444", null));
        
        return tutorialGrpCourseList;
    }

}
