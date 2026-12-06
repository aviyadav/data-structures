package com.instanceofjava.insertionsort;

import com.instanceofjava.CsvReader;
import java.io.IOException;

public class InsertionSort {

    public static int[] doInsertionSort(int[] array) {

        int temp;

        for (int i = 1; i < array.length; i++) {

            for (int j = i; j > 0; j--) {
                if (array[j] < array[j - 1]) {
                    temp = array[j];
                    array[j] = array[j - 1];
                    array[j - 1] = temp;
                }
            }

        }
        return array;
    }

    static void printArray(int[] inputarray) {

        for (int i : inputarray) {
            System.out.print(i);
            System.out.print(", ");
        }
        System.out.println();
    }

    public static void main(String a[]) throws IOException {

        int[] array = a.length > 0 ? CsvReader.readInts(a[0]) : new int[] {16, 12, 3, 11, 9, 21, 5, 6};

        System.out.println("Before sorting elements");
        printArray(array);

        int[] resarray = doInsertionSort(array);

        System.out.println("After sorting elements");
        printArray(array);

    }
}
