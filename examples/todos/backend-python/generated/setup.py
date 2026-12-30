import sys

from setuptools import Extension, setup

extension_compile_args = ["/std:c11", "/experimental:c11atomics"] if sys.platform == "win32" else []

setup(
    name="todos_contract",
    version="0.1.0",
    python_requires=">=3.10",
    packages=["todos_contract"],
    package_data={ "todos_contract": ["py.typed", "*.pyi", "*.dll", "*.dylib", "*.so"] },
    ext_modules=[
        Extension(
            "todos_contract._native",
            sources=["todos_contract/_native.c"],
            extra_compile_args=extension_compile_args,
        ),
    ],
    zip_safe=False,
)
