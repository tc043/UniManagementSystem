import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.Scanner;

/**
 * Prints how Java 21 handles the number conversions the port emulates, one
 * case per line: kind TAB input TAB result. rust/app/src/java/oracle.rs reads
 * the output (rust/app/src/java/number_oracle.tsv) and checks the Rust
 * helpers against every line. Regenerate with rust/tools/oracle/regen.sh.
 */
public class NumberOracle {
    static String esc(String s) {
        StringBuilder b = new StringBuilder();
        for (char c : s.toCharArray()) {
            if (c < 0x20 || c > 0x7e || c == '\\') b.append(String.format("\\u%04x", (int) c));
            else b.append(c);
        }
        return b.toString();
    }

    static void out(String kind, String in, String result) {
        System.out.println(kind + "\t" + esc(in) + "\t" + esc(result));
    }

    static String cps(String s) {
        StringBuilder b = new StringBuilder();
        s.codePoints().forEach(c -> b.append(b.length() == 0 ? "" : " ").append(Integer.toHexString(c)));
        return b.toString();
    }

    public static void main(String[] args) {
        String[] strings = {
            "0", "7", "+5", "-0", "007", "-12", " 5", "5 ", "", "-", "+", "2147483647", "2147483648",
            "-2147483648", "-2147483649", "99999999999", "1,000", "1,000,000", "0,000", "1,00", "12,345",
            "1234,567", "-1,000", "+1,000", ",100", "1.0", "1.", ".5", "+.5", "-.5", ".", "1e3", "1E3",
            "1e+3", "1e-3", "1e", "e3", "1.5e2", "1,000.5", "1,000e2", "NaN", "-NaN", "+NaN", "Infinity",
            "-Infinity", "+Infinity", "infinity", "inf", "∞", "-∞", "1d", "1D", "1f", "1F",
            "1.5d", "0x1p3", "0X1P3", "0x1.8p1", "-0x1p-2", "0x1p3d", "0x.8p1", "0x1", "0xp1",
            "0x1.fffffffffffff8p0", "0x1.fffffffffffff7p0", "0x1p-1074", "0x1p-1075", "0x1.8p-1075",
            "0x1p1024", "0x1.fffffffffffffp1023", "0x0.0000000000001p-1022", "0x123456789abcdef123p0",
            "1_000", "abc", "12abc", "3.75", "4.5", "2.5", "777", "1080.50",
            "١٢", "１２", "१", "-١", "١,٢٣٤", "١.٢",
            "1 ", " 1", "\t2.5\t", "4.9e-324", "1e400", "-1e400", "1e-400", "2.2250738585072014E-308",
            "0.1", "0.30000000000000004", "123456789012345678901234567890",
            "\uD835\uDFCF\uD835\uDFD0", "-\uD835\uDFCF", "0x1.0000001p0f", "0x1.8", "0x.8", "1,000.",
            "\u0660,\u0661\u0662\u0663", "0,123", "1e\u0663", "\u0661e3", "\u0661.5", "0x1.8P+1", "0x1.8p1x",
            "1e99999999999", "-1e-99999999999", "0x1p99999999999", "0x0p0", "-0x0.0p0", "1.5E", "1.5e+",
            "1,0000", "12,34,567", "+-1", "--1", "\u2212" + "1", "\uff0d1", "1,000,00",
        };
        for (String s : strings) {
            String r;
            try { r = Integer.toString(Integer.parseInt(s)); } catch (Exception e) { r = e.toString(); }
            out("parseInt", s, r);
            try { r = Double.toString(Double.parseDouble(s)); } catch (Exception e) { r = e.toString(); }
            out("parseDouble", s, r);
            if (!s.isEmpty() && s.trim().equals(s) && !s.contains(" ")) {
                Scanner sc = new Scanner(s);
                if (sc.hasNextInt()) {
                    r = "int " + sc.nextInt();
                } else {
                    try { sc.nextInt(); r = "no"; } catch (Exception e) { r = "no " + e; }
                }
                out("nextInt", s, r);
                sc = new Scanner(s);
                if (sc.hasNextDouble()) {
                    r = "double " + Double.toString(sc.nextDouble());
                } else {
                    try { sc.nextDouble(); r = "no"; } catch (Exception e) { r = "no " + e; }
                }
                out("nextDouble", s, r);
            }
        }
        List<Double> doubles = new ArrayList<>();
        double[] fixed = {
            0.0, -0.0, 1.0, 777.0, 2299.7, 0.001, 1e-3, 1e-4, 1e7, 9999999.0, 1234567.0, 1.5e300, 0.125,
            1.005, 2.675, 9.995, 0.004, 0.005, 0.015, 1e20, 1e21, 1e22, 123456789.125, 0.5, 1.5, 2.5,
            -2.5, 3.27, 1080.5, 8554.0, 1968.0, Double.MIN_VALUE, Double.MAX_VALUE, Double.MIN_NORMAL,
            Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 0.1 + 0.2, 100.0 / 3.0,
            2.0 / 3.0, 4.35, 0.045, 1.0E-5, 5e-324,
        };
        for (double d : fixed) doubles.add(d);
        Random rnd = new Random(20261215L);
        for (int i = 0; i < 1500; i++) doubles.add(Double.longBitsToDouble(rnd.nextLong()));
        for (int i = 0; i < 1500; i++) doubles.add(Math.round(rnd.nextDouble() * 1e6) / 1000.0);
        for (int i = 0; i < 200; i++) doubles.add(rnd.nextInt(100000) / 8.0 + 0.0625 * rnd.nextInt(3));
        for (int i = 0; i < 200; i++) doubles.add(rnd.nextDouble() * Math.pow(10, rnd.nextInt(40) - 20));
        for (double d : doubles) {
            String bits = "0x" + Long.toHexString(Double.doubleToRawLongBits(d));
            if (Double.isNaN(d)) bits = "NaN";
            out("toString", bits, Double.toString(d));
            if (Math.abs(d) < 1e30 || Double.isNaN(d) || Double.isInfinite(d)) {
                out("format2", bits, String.format("%.2f", d));
                out("format1", bits, String.format("%.1f", d));
                out("format0", bits, String.format("%.0f", d));
            }
        }
        // Case mapping: String.toUpperCase/toLowerCase (Locale.ENGLISH, which
        // is what the en_US default gives) and the one-char Character
        // mappings that equalsIgnoreCase uses, for every code point that
        // changes under any of them.
        java.util.Locale en = java.util.Locale.ENGLISH;
        for (int cp = 0; cp <= Character.MAX_CODE_POINT; cp++) {
            if (Character.isSurrogate((char) cp) && cp <= 0xffff) continue;
            String s = new String(Character.toChars(cp));
            String up = s.toUpperCase(en), lo = s.toLowerCase(en);
            int su = Character.toUpperCase(cp), sl = Character.toLowerCase(cp);
            if (!up.equals(s) || !lo.equals(s) || su != cp || sl != cp) {
                System.out.println("case\t" + Integer.toHexString(cp) + "\t" + cps(up) + ";" + cps(lo) + ";"
                    + Integer.toHexString(su) + ";" + Integer.toHexString(sl));
            }
        }
        // equalsIgnoreCase of each such code point against the ASCII letters
        // and its own one-char mappings: the code points it equals.
        for (int cp = 0x80; cp <= Character.MAX_CODE_POINT; cp++) {
            if (Character.isSurrogate((char) cp) && cp <= 0xffff) continue;
            String s = new String(Character.toChars(cp));
            java.util.TreeSet<Integer> cands = new java.util.TreeSet<>();
            for (int c = 'A'; c <= 'z'; c++) if (Character.isLetter(c)) cands.add(c);
            cands.add(Character.toUpperCase(cp));
            cands.add(Character.toLowerCase(cp));
            cands.add(Character.toTitleCase(cp));
            StringBuilder eq = new StringBuilder();
            boolean interesting = false;
            for (int c : cands) {
                if (c == cp) continue;
                boolean e = s.equalsIgnoreCase(new String(Character.toChars(c)));
                if (e) eq.append(eq.length() == 0 ? "" : " ").append(Integer.toHexString(c));
                if (e || c >= 0x80) interesting = true;
            }
            if (interesting) System.out.println("eqic\t" + Integer.toHexString(cp) + "\t" + eq);
        }
        String[] words = {"\u039f\u0394\u039f\u03a3", "\u03a3", "A\u03a3 B", "\u03a3A", "\u0391\u03a3.", "a\u03a3\u0301",
            "Stra\u00dfe", "\u0130stanbul", "I\u0307", "\ufb01ne", "\u1e9e", "\u01c5", "Emily Wong", "bacs1111"};
        for (String w : words) {
            System.out.println("upper\t" + esc(w) + "\t" + esc(w.toUpperCase(en)));
            System.out.println("lower\t" + esc(w) + "\t" + esc(w.toLowerCase(en)));
        }

        // Character.digit(cp, 10) for every code point where it is not -1.
        // Integer.parseInt and the Scanner patterns accept any of these.
        for (int cp = 0; cp <= Character.MAX_CODE_POINT; cp++) {
            int d = Character.digit(cp, 10);
            if (d != -1 || Character.isDigit(cp)) {
                System.out.println("digit\t" + Integer.toHexString(cp) + "\t" + d + (Character.isDigit(cp) ? "" : " notIsDigit"));
            }
        }
    }
}
