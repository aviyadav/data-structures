package com.instanceofjava;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

public final class CsvReader {
    private CsvReader() {}

    public static int[] readInts(String path) throws IOException {
        List<String> lines = Files.readAllLines(Paths.get(path), StandardCharsets.UTF_8);
        List<Integer> values = new ArrayList<>();
        boolean first = true;
        for (String raw : lines) {
            String line = raw.trim();
            if (line.isEmpty()) {
                continue;
            }
            if (first) {
                first = false;
                if ("value".equalsIgnoreCase(line.replace("\"", ""))) {
                    continue;
                }
            }
            values.add(Integer.parseInt(line));
        }
        if (values.isEmpty()) {
            throw new IllegalArgumentException("CSV file contains no integers: " + path);
        }
        int[] result = new int[values.size()];
        for (int i = 0; i < values.size(); i++) {
            result[i] = values.get(i);
        }
        return result;
    }
}
