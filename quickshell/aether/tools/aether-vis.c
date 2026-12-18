#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

#define SAMPLE_RATE 44100.0
#define FRAME_SIZE 735
#define NUM_BARS 24

static volatile sig_atomic_t running = 1;
static void on_sig(int s) { (void)s; running = 0; }

int main(void) {
    signal(SIGINT, on_sig);
    signal(SIGTERM, on_sig);
    signal(SIGPIPE, on_sig);

    double coeffs[NUM_BARS];
    for (int i = 0; i < NUM_BARS; i++) {
        double t = (double)i / (double)(NUM_BARS - 1);
        double f = 55.0 * pow(12000.0 / 55.0, t);
        coeffs[i] = 2.0 * cos(2.0 * M_PI * f / SAMPLE_RATE);
    }

    double win[FRAME_SIZE];
    for (int n = 0; n < FRAME_SIZE; n++) {
        win[n] = 0.5 * (1.0 - cos(2.0 * M_PI * n / (FRAME_SIZE - 1)));
    }

    FILE *pipe = popen(
        "parec --format=s16le --rate=44100 --channels=1 --latency-msec=16 -d @DEFAULT_MONITOR@ 2>/dev/null",
        "r"
    );
    if (!pipe) return 1;

    int16_t buf[FRAME_SIZE];
    double samples[FRAME_SIZE];
    double smooth[NUM_BARS] = {0};
    double agc = 0.15;

    setvbuf(stdout, NULL, _IOLBF, 0);

    while (running) {
        size_t got = fread(buf, sizeof(int16_t), FRAME_SIZE, pipe);
        if (got < FRAME_SIZE) {
            if (feof(pipe) || ferror(pipe)) break;
            continue;
        }

        double peak = 0.0;
        for (int n = 0; n < FRAME_SIZE; n++) {
            samples[n] = ((double)buf[n] / 32768.0) * win[n];
        }

        double mags[NUM_BARS];
        for (int b = 0; b < NUM_BARS; b++) {
            double c = coeffs[b];
            double s0 = 0.0, s1 = 0.0, s2 = 0.0;
            for (int n = 0; n < FRAME_SIZE; n++) {
                s0 = samples[n] + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            double power = s1 * s1 + s2 * s2 - c * s1 * s2;
            if (power < 0.0) power = 0.0;
            double tilt = 1.0 + 0.08 * b;
            double mag = (sqrt(power) / (FRAME_SIZE * 0.22)) * tilt;
            mags[b] = mag;
            if (mag > peak) peak = mag;
        }

        agc = (peak > agc) ? (agc * 0.7 + peak * 0.3) : (agc * 0.992 + 0.008 * 0.12);
        if (agc < 0.08) agc = 0.08;

        for (int b = 0; b < NUM_BARS; b++) {
            double norm = mags[b] / agc;
            if (norm > 1.0) norm = 1.0;
            if (norm < 0.02) norm = 0.0;
            smooth[b] = (norm > smooth[b]) ? (smooth[b] * 0.35 + norm * 0.65) : (smooth[b] * 0.78 + norm * 0.22);
            if (b > 0) putchar(' ');
            printf("%.2f", smooth[b]);
        }
        putchar('\n');
    }

    pclose(pipe);
    return 0;
}
