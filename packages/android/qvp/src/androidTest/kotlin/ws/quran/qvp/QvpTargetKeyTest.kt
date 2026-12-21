// A device's regular expressions are ICU's, where `\d` matches any Unicode digit. The JVM's match
// ASCII digits only. So this case of TypesTest.kt runs on a device too.
package ws.quran.qvp

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class QvpTargetKeyTest {
    @Test
    fun aTargetKeyTakesAsciiDigitsOnly() {
        assertArrayEquals(Target.ayah(2, 255).arr, Target.parse("2:255").arr)
        for (key in listOf("line:٧", "surah:٣٦", "٢:٢٥٥", "٢:٢٥٥:٣", "٢:٢٥٥-٢٥٧"))
            assertThrows(key, IllegalArgumentException::class.java) { Target.parse(key) }
    }
}
