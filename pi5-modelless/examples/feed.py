"""Synthetic 10 Hz CSV producer; replace with your calibrated sensor adapter."""
import math
import time
for i in range(1000):
    print(f"{26+2*math.sin(i/100):.3f},55,700,120,68", flush=True)
    time.sleep(0.1)
