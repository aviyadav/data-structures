# Java sorting algorithms

This project contains five standalone sorting demos. Each demo runs on a hard-coded integer array and prints the result; bubble sort prints the array after each pass. No runtime dependencies or command-line arguments are required.

## Build with Maven

Install JDK 8 or newer and Maven 3.6.3 or newer. Make sure `mvn` and `java` are on your `PATH`. From the repository root:

```sh
cd java-algorithms
mvn clean package
```

Maven compiles the sources in `src/main/java` and writes `target/java-algorithms-1.0-SNAPSHOT.jar`. The JAR targets Java 8.

## Run the demos

From `java-algorithms`, run the JAR to launch merge sort by default:

```sh
java -jar target/java-algorithms-1.0-SNAPSHOT.jar
```

To choose a demo explicitly, run one of these commands:

```sh
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.bubblesort.BubbleSortExample
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.insertionsort.InsertionSort
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.selectionsort.SelectionSortInJava
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.mergesortalgorithm.MergeSortAlgorithm
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.quicksort.QuickSort
```

With data (CSV)

```sh
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.bubblesort.BubbleSortExample ../data/random_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.insertionsort.InsertionSort ../data/random_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.selectionsort.SelectionSortInJava ../data/random_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.mergesortalgorithm.MergeSortAlgorithm ../data/random_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.quicksort.QuickSort ../data/random_100.csv
```



To run any demo on a CSV dataset from [`data/`](../data), pass the file path as an argument:

```sh
java -jar target/java-algorithms-1.0-SNAPSHOT.jar ../data/random_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.quicksort.QuickSort ../data/reverse_sorted_100.csv
java -cp target/java-algorithms-1.0-SNAPSHOT.jar com.instanceofjava.selectionsort.SelectionSortInJava ../data/random_100.csv


```
