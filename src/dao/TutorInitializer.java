package dao;

import adt.DoublyLinkedList;
import entity.Tutor;

public class TutorInitializer {

    public DoublyLinkedList<Tutor> initializeTutor() {
        DoublyLinkedList<Tutor> tutorList = new DoublyLinkedList<>();
        tutorList.add(new Tutor("CHAN WEI KIEN", 30, "M", "DEGREE"));
        tutorList.add(new Tutor("CHONG WEI LE", 40, "M", "DEGREE"));
        tutorList.add(new Tutor("KONG JIA XIN", 25, "M", "MASTER"));
        tutorList.add(new Tutor("JEERY TAY KIEN MUN", 35, "F", "DOCTORATE"));
        tutorList.add(new Tutor("YAP JIE YING", 30, "F", "DOCTORATE"));
        tutorList.add(new Tutor("WONG JIA MEI", 50, "F", "MASTER"));
        
        return tutorList;
    }

}
