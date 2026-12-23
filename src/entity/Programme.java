package entity;

import adt.DoublyLinkedList;
import adt.LinkedQueue;

/**
 *
 * @author User
 */
public class Programme {

    private String programmeId;
    private String programmeName;
    private DoublyLinkedList<TutorialGroup> tutorialGroupList;
    private LinkedQueue<Student> waitingListQueue;

    public Programme(String programmeId, String programmeName) {
        this.programmeId = programmeId;
        this.programmeName = programmeName;
        tutorialGroupList = new DoublyLinkedList<>();
        waitingListQueue = new LinkedQueue<>();
    }

    public String getProgrammeId() {
        return programmeId;
    }

    public void setProgrammeId(String programmeId) {
        this.programmeId = programmeId;
    }

    public String getProgrammeName() {
        return programmeName;
    }

    public void setProgrammeName(String programmeName) {
        this.programmeName = programmeName;
    }

    public DoublyLinkedList<TutorialGroup> getTutorialGroupList() {
        return tutorialGroupList;
    }

    public LinkedQueue<Student> getWaitingListQueue() {
        return waitingListQueue;
    }

    @Override
    public String toString() {
        return "Programme{" + "programmeId=" + programmeId + ", tutorialGroupList=" + tutorialGroupList + '}';
    }

}
