import time
import numpy as np
from OTTools import TransportationProblem

# 1. Datos del caso computacional
matriz_costos = np.array([
    [8,  6,  10, 9,  7],
    [9,  12, 13, 7,  5],
    [14, 9,  16, 5,  11],
    [6,  8,  7,  12, 9]
])
vector_oferta = np.array([120, 150, 100, 130])
vector_demanda = np.array([80, 110, 90, 120, 100])

# 2. Creación del problema
# (Convertimos las matrices a listas porque OTTools a veces prefiere ese formato)
tp = TransportationProblem(
    matriz_costos.tolist(), 
    vector_oferta.tolist(), 
    vector_demanda.tolist()
)

# 3. Medición del tiempo de ejecución
inicio = time.perf_counter()  # Inicia el cronómetro

# Resolvemos con MODI (que internamente usa VAM para la solución inicial)
resultado = tp.solve('MODI')

fin = time.perf_counter()     # Detiene el cronómetro

# 4. Cálculo del tiempo y del costo
tiempo_segundos = fin - inicio
tiempo_milisegundos = tiempo_segundos * 1000

# Extraemos la matriz de asignación y calculamos el costo
matriz_asignacion = np.array(resultado)
costo_total = np.sum(matriz_asignacion * matriz_costos)

# 5. Impresión de resultados
print("=== RESULTADOS ===")
print("Matriz de asignación:")
print(matriz_asignacion)
print("-" * 30)
print(f"Costo mínimo total: ${costo_total:.2f}")
print(f"Tiempo de ejecución: {tiempo_segundos:.6f} segundos")
print(f"Tiempo de ejecución: {tiempo_milisegundos:.4f} ms")